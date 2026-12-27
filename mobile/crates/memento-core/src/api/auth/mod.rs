//! Sign-in: prelogin, the password step and the second factor (protocol doc §1.2, §1.3).
//! Neither request is ever retried here: on 429 or 503 the error carries `Retry-After`, and
//! the caller decides.

use std::fmt;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

use super::client::{ApiClient, TokenFields, json_body, secret, token_pair_of};
use super::{ApiError, AuthFailure, HttpRequest, Method};
use crate::crypto::encoding::b64std_decode_exact;
use crate::crypto::login::AUTH_SALT_BYTES;
use crate::crypto::{AuthHash, Prelogin, check_params, derive_auth_hash};

/// How long the password step's credential is kept for the second factor (as the extension).
const SECOND_FACTOR_TTL: Duration = Duration::from_secs(5 * 60);
/// A 6-digit TOTP code or an `XXXX-XXXX` backup code (the login route's bounds).
const TWO_FACTOR_CODE_LEN: std::ops::RangeInclusive<usize> = 6..=9;

/// How a sign-in step ended.
#[derive(Debug)]
#[non_exhaustive]
pub enum LoginOutcome {
    /// Signed in: the client holds the session.
    SignedIn(SignedInUser),
    /// The account has two-factor authentication: ask for a code and call
    /// [`ApiClient::login_second_factor`] within 5 minutes.
    SecondFactorRequired(PendingLogin),
    /// The server refused the two-factor or backup code. Ask for another and call
    /// [`ApiClient::login_second_factor`] again with this; the 5 minutes still count from
    /// the password step.
    SecondFactorRejected(PendingLogin),
}

/// The account that signed in. `Debug` prints the lengths of the id and the email, never
/// the email.
#[derive(Clone, PartialEq, Eq)]
pub struct SignedInUser {
    pub user_id: String,
    pub email: String,
    pub two_factor_enabled: bool,
    /// The server stores this account's credential with older Argon2id parameters than its
    /// default. Shown only; the client does not upgrade it (an account below the client's
    /// floor is already refused at prelogin).
    pub kdf_upgrade: bool,
}

/// The password step's credential, kept for the second factor. Expires 5 minutes after the
/// password step; no `Clone`, and the credential is wiped on drop. Finish it on the client
/// that issued it: any other client refuses it as expired.
pub struct PendingLogin {
    email: String,
    auth_hash: AuthHash,
    /// The password step's time, on the issuing client's clock.
    created: Duration,
    /// The issuing client's [`ApiClient::id`]: another client's clock has another origin.
    issuer: u64,
}

impl fmt::Debug for SignedInUser {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SignedInUser")
            .field("user_id_len", &self.user_id.len())
            .field("email_len", &self.email.len())
            .field("two_factor_enabled", &self.two_factor_enabled)
            .field("kdf_upgrade", &self.kdf_upgrade)
            .finish()
    }
}

/// Never prints the email or the credential.
impl fmt::Debug for PendingLogin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PendingLogin").finish_non_exhaustive()
    }
}

impl ApiClient {
    /// `POST /api/auth/prelogin`: the salt and Argon2id parameters for `email`. An answer
    /// outside the clients' limits (formats §1.2: below 64 MiB, `t` outside 3..=4, another
    /// algorithm) or with a malformed salt is refused as [`ApiError::Crypto`] before any
    /// hashing: a compromised server must not get a cheap hash.
    pub fn prelogin(&self, email: &str) -> Result<Prelogin, ApiError> {
        check_email(email)?;
        #[derive(Serialize)]
        struct PreloginBody<'a> {
            email: &'a str,
        }
        let req = HttpRequest::new(Method::Post, "/api/auth/prelogin")
            .with_json_body(json_body(&PreloginBody { email }));
        let resp = self.transport.send(req)?.into_result()?;
        let prelogin: Prelogin =
            serde_json::from_slice(&resp.body).map_err(|_| ApiError::Decode)?;
        check_params(&prelogin.kdf).map_err(ApiError::Crypto)?;
        b64std_decode_exact::<AUTH_SALT_BYTES>(&prelogin.salt).map_err(ApiError::Crypto)?;
        Ok(prelogin)
    }

    /// Signs in with a password: prelogin, Argon2id (64 MiB; it takes a moment), then
    /// `POST /api/auth/login` with the derived `authHash`. The password never leaves the
    /// device.
    pub fn login(&self, email: &str, password: &str) -> Result<LoginOutcome, ApiError> {
        let prelogin = self.prelogin(email)?;
        let auth_hash = derive_auth_hash(password, &prelogin).map_err(ApiError::Crypto)?;
        let pending = PendingLogin {
            email: email.to_owned(),
            auth_hash,
            created: self.clock.now(),
            issuer: self.id,
        };
        self.send_login(pending, None)
    }

    /// The second step of a two-factor sign-in: `code` is a 6-digit TOTP code or a backup
    /// code. Whitespace is removed; anything not 6 to 9 characters is
    /// `InvalidInput("two_factor_code")` and nothing is sent. Over 5 minutes after the
    /// password step it is `InvalidInput("second factor expired")`: sign in again. A `pending`
    /// from another client is refused the same way, with nothing sent.
    ///
    /// A wrong code is `Ok(SecondFactorRejected(pending))`, so another code can be tried
    /// without a new prelogin or Argon2id. Any other error consumes `pending`.
    pub fn login_second_factor(
        &self,
        pending: PendingLogin,
        code: &str,
    ) -> Result<LoginOutcome, ApiError> {
        if pending.issuer != self.id
            || self.clock.now().saturating_sub(pending.created) >= SECOND_FACTOR_TTL
        {
            return Err(ApiError::InvalidInput("second factor expired"));
        }
        // Authenticators show `123 456`; a pasted code may carry a newline.
        let mut trimmed = Zeroizing::new(String::with_capacity(code.len()));
        trimmed.extend(code.chars().filter(|c| !c.is_whitespace()));
        let code = trimmed;
        if !TWO_FACTOR_CODE_LEN.contains(&code.chars().count()) {
            return Err(ApiError::InvalidInput("two_factor_code"));
        }
        self.send_login(pending, Some(&code))
    }

    /// `POST /api/auth/login` with the credential in `pending`, and `twoFactorCode` on the
    /// second step only.
    fn send_login(
        &self,
        pending: PendingLogin,
        two_factor_code: Option<&str>,
    ) -> Result<LoginOutcome, ApiError> {
        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        struct LoginBody<'a> {
            email: &'a str,
            auth_hash: &'a str,
            device_id: &'a str,
            device_name: &'a str,
            device_type: &'a str,
            #[serde(skip_serializing_if = "Option::is_none")]
            two_factor_code: Option<&'a str>,
        }
        let auth_hash = Zeroizing::new(pending.auth_hash.as_wire());
        let device = self.config.device();
        let body = json_body(&LoginBody {
            email: &pending.email,
            auth_hash: &auth_hash,
            device_id: device.device_id(),
            device_name: device.device_name(),
            device_type: device.device_type().as_str(),
            two_factor_code,
        });
        drop(auth_hash);
        let req = HttpRequest::new(Method::Post, "/api/auth/login").with_json_body(body);
        let resp = match self.transport.send(req)?.into_result() {
            Ok(resp) => resp,
            Err(ApiError::Unauthorized(AuthFailure::InvalidTwoFactorCode))
                if two_factor_code.is_some() =>
            {
                return Ok(LoginOutcome::SecondFactorRejected(pending));
            }
            Err(err) => return Err(err),
        };

        let answer: LoginAnswer =
            serde_json::from_slice(&resp.body).map_err(|_| ApiError::Decode)?;
        if answer.requires_two_factor {
            return Ok(LoginOutcome::SecondFactorRequired(pending));
        }
        drop(pending);
        let user = answer.user.ok_or(ApiError::Decode)?;
        let pair = token_pair_of(TokenFields {
            access_token: answer.access_token,
            refresh_token: answer.refresh_token,
            expires_in: answer.expires_in,
        })?;
        self.start_session(pair)?;
        Ok(LoginOutcome::SignedIn(SignedInUser {
            user_id: user.id,
            email: user.email,
            two_factor_enabled: user.two_factor_enabled,
            kdf_upgrade: answer.kdf_upgrade,
        }))
    }
}

/// The 200 answers of `POST /api/auth/login`: two-factor needed, or the session. Tokens are
/// moved into zeroizing buffers as they are read; other fields are ignored.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LoginAnswer {
    #[serde(default)]
    requires_two_factor: bool,
    #[serde(default, deserialize_with = "secret")]
    access_token: Option<Zeroizing<String>>,
    #[serde(default, deserialize_with = "secret")]
    refresh_token: Option<Zeroizing<String>>,
    #[serde(default)]
    expires_in: Option<u64>,
    #[serde(default)]
    user: Option<LoginUser>,
    #[serde(default)]
    kdf_upgrade: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LoginUser {
    id: String,
    email: String,
    #[serde(default)]
    two_factor_enabled: bool,
}

/// Not blank and at most 254 bytes (RFC 5321); the server checks the rest.
fn check_email(email: &str) -> Result<(), ApiError> {
    if email.trim().is_empty() || email.len() > 254 {
        return Err(ApiError::InvalidInput("email"));
    }
    Ok(())
}

#[cfg(test)]
mod tests;
