//! What can go wrong talking to the backend ([`ApiError`], [`NetworkError`]), and how an error
//! response maps onto it (protocol doc §0.2): its `code` first, then the exact messages, then
//! its status.
//!
//! The child module `body` reads the error body leniently and skips every field the mapping
//! does not use without copying it. An `ApiError` carries no token, body or server message,
//! and its `Display` is fixed English.

use std::fmt;
use std::time::Duration;

use super::HttpResponse;
use crate::crypto::CryptoError;

mod body;
use body::{ErrorBody, is_thing_not_found, kept_code, kept_id};

/// Why a request failed. Carries no token, no response body and no server message: only
/// fixed reasons, the status, a backend error `code`, validation field paths and a link id.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ApiError {
    /// The base URL is not HTTPS (or, with the `loopback-http` feature, plain HTTP to
    /// loopback). Refused before any I/O.
    InsecureUrl,
    /// A value given to the client cannot be sent as it is (the name says which).
    InvalidInput(&'static str),
    /// No complete answer arrived.
    Network(NetworkError),
    /// 429. Wait at least `retry_after` (when given) before trying again.
    RateLimited { retry_after: Option<Duration> },
    /// 503, including `PASSWORD_SERVICE_BUSY`: not a failed attempt; try again after
    /// `retry_after` (when given).
    ServiceBusy { retry_after: Option<Duration> },
    /// 401.
    Unauthorized(AuthFailure),
    /// 403.
    Forbidden(ForbiddenReason),
    /// 404: an item this account does not have, a folder it named, or the route.
    NotFound(NotFoundReason),
    /// 409.
    Conflict(ConflictReason),
    /// 400 `Validation failed`: the request fields the server named (`details[].path`), or none.
    Validation { fields: Vec<String> },
    /// 400 on a link create: this account already saved the URL, as `existing_id`.
    DuplicateUrl { existing_id: Option<String> },
    /// Any other answer: its status, and the backend's error `code` if it sent one.
    Server { status: u16, code: Option<String> },
    /// A 2xx whose body could not be read as the expected JSON.
    Decode,
    /// The server answered with a format this client is too old for (an account key version
    /// other than 1): the app should ask the user to update it.
    Unsupported,
    /// The session is over (refresh token rejected or revoked): sign in again.
    SessionEnded,
    /// The caller's token store failed to save a rotated refresh token.
    TokenStore,
    /// The sign-in credential could not be derived: a prelogin answer outside the clients'
    /// limits or with a malformed salt (refused before any hashing), or Argon2id could not run
    /// (`OutOfMemory`, `Unavailable`: try again). Never a wrong password.
    Crypto(CryptoError),
}

/// Why no complete answer arrived.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum NetworkError {
    /// DNS failed or the connection was refused or dropped while connecting.
    Connect,
    /// The connect (10 s) or whole-request (30 s) timeout ran out.
    Timeout,
    /// The TLS handshake failed, including an untrusted certificate.
    Tls,
    /// The connection failed mid-request, or the answer was not valid HTTP.
    Io,
    /// The response body is over the 32 MiB cap. A list page can grow past it (a page of 1000
    /// notes with large content, or of vault items with many fields): the caller must ask
    /// again with a smaller [`ListQuery::limit`](super::ListQuery::limit), halving it down to
    /// 1, rather than retry the same request. A single item over the cap cannot be read.
    TooLarge,
    /// The app stopped the request (it ended the session); it may have reached the server.
    /// Never retried.
    Cancelled,
}

/// Which 401 it was. The backend tells them apart by message only.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum AuthFailure {
    /// `Token expired`: refresh once and retry.
    TokenExpired,
    /// `Access token required`, `Invalid token`, `Invalid token - user not found`.
    TokenInvalid,
    /// `Token revoked`: the session was revoked (sign-out everywhere, password change, device
    /// revoked). Never refresh: sign out.
    TokenRevoked,
    /// Sign-in: wrong email or password (also an account locked for an unfamiliar network).
    InvalidCredentials,
    /// Sign-in: wrong two-factor or backup code.
    InvalidTwoFactorCode,
    /// Sign-in: the email address is not verified yet (the server sent the link again).
    EmailNotVerified,
    /// Refresh: the refresh token is unknown, expired or reused. The session is over.
    InvalidRefreshToken,
    /// A 401 with any other message.
    Other,
}

/// Which 403 it was.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ForbiddenReason {
    /// `DEVICE_APPROVAL_REQUIRED`: this device is not approved yet; run device approval.
    DeviceApprovalRequired,
    /// `Email verification required`.
    EmailVerificationRequired,
    /// `DEVICE_REVOKED` or `This device has been revoked`.
    DeviceRevoked,
    /// `Device identity does not match`: the device key does not match the one on record.
    DeviceIdentityMismatch,
    /// A 403 with any other message.
    Other,
}

/// Which 409 it was.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ConflictReason {
    /// `SESSION_CHANGED`: sign-in raced a revocation; sign in again.
    SessionChanged,
    /// `IDEMPOTENCY_IN_PROGRESS`: the same create is still running; retry later with the same
    /// key.
    IdempotencyInProgress,
    /// `DEVICE_IDENTITY_CHANGED`: an approved device presented a new public key.
    DeviceIdentityChanged,
    /// `DEVICE_REQUEST_PENDING`: another session holds this device id's pending request.
    DeviceRequestPending,
    /// `ACCOUNT_KEY_NOT_ACTIVE` or `Account key is not active`.
    AccountKeyNotActive,
    /// `VERSION_CONFLICT`: the item changed since the `expectedVersion` sent.
    VersionConflict,
    /// A 409 with any other code or message.
    Other,
}

/// Which 404 it was. The backend tells them apart by message only.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum NotFoundReason {
    /// `<Thing> not found` (`Note not found`, `Vault item not found`, `AI prompt not found`,
    /// `Link not found`, ...): the item the request named is gone or belongs to another
    /// account.
    Item,
    /// `Folder not found`: the `folderId` a create or update sent names no folder of this
    /// account. The item itself may still exist.
    Folder,
    /// Any other 404, including `Route not found` (a route this server does not have).
    Other,
}

/// At most this many validation field paths are kept.
const MAX_FIELDS: usize = 32;
/// Longest validation field path kept; a longer one is dropped.
const MAX_PATH_LEN: usize = 200;

impl ApiError {
    /// Maps a non-2xx response: its `code` first, then the exact messages of protocol doc
    /// §0.2, then its status. The body is read leniently: a body that is not JSON (the
    /// text/html 429 of some limiters) or has unexpected fields still maps by status.
    pub fn from_response(resp: &HttpResponse) -> ApiError {
        let body: ErrorBody = serde_json::from_slice(&resp.body).unwrap_or_default();
        let retry_after = resp.retry_after;
        let code = body.code.0.as_deref();
        let message = body.error.0.as_deref();

        match code {
            Some("DEVICE_APPROVAL_REQUIRED") => {
                return Self::Forbidden(ForbiddenReason::DeviceApprovalRequired);
            }
            Some("DEVICE_REVOKED") => return Self::Forbidden(ForbiddenReason::DeviceRevoked),
            Some("SESSION_CHANGED") => return Self::Conflict(ConflictReason::SessionChanged),
            Some("IDEMPOTENCY_IN_PROGRESS") => {
                return Self::Conflict(ConflictReason::IdempotencyInProgress);
            }
            Some("DEVICE_IDENTITY_CHANGED") => {
                return Self::Conflict(ConflictReason::DeviceIdentityChanged);
            }
            Some("DEVICE_REQUEST_PENDING") => {
                return Self::Conflict(ConflictReason::DeviceRequestPending);
            }
            Some("ACCOUNT_KEY_NOT_ACTIVE") => {
                return Self::Conflict(ConflictReason::AccountKeyNotActive);
            }
            Some("VERSION_CONFLICT") => return Self::Conflict(ConflictReason::VersionConflict),
            Some("PASSWORD_SERVICE_BUSY") => return Self::ServiceBusy { retry_after },
            Some("REAUTH_GUESS_CAP") => return Self::RateLimited { retry_after },
            _ => {}
        }

        match resp.status {
            400 => {
                let existing_id = body.existing_id.0.as_deref().and_then(kept_id);
                if existing_id.is_some() || message == Some("Link with this URL already exists") {
                    return Self::DuplicateUrl { existing_id };
                }
                if let Some(code) = code {
                    return Self::Server {
                        status: 400,
                        code: kept_code(code),
                    };
                }
                Self::Validation {
                    fields: body.details.0,
                }
            }
            401 => Self::Unauthorized(match message {
                Some("Token expired") => AuthFailure::TokenExpired,
                Some(
                    "Access token required" | "Invalid token" | "Invalid token - user not found",
                ) => AuthFailure::TokenInvalid,
                Some("Token revoked") => AuthFailure::TokenRevoked,
                Some("Invalid credentials") => AuthFailure::InvalidCredentials,
                Some("Invalid two-factor authentication code") => AuthFailure::InvalidTwoFactorCode,
                Some("Email not verified. Please check your inbox for the verification link.") => {
                    AuthFailure::EmailNotVerified
                }
                Some("Invalid refresh token") => AuthFailure::InvalidRefreshToken,
                _ => AuthFailure::Other,
            }),
            403 => Self::Forbidden(match message {
                Some("Email verification required") => ForbiddenReason::EmailVerificationRequired,
                Some("This device has been revoked") => ForbiddenReason::DeviceRevoked,
                Some("Device identity does not match") => ForbiddenReason::DeviceIdentityMismatch,
                _ => ForbiddenReason::Other,
            }),
            404 => Self::NotFound(match message {
                Some("Folder not found") => NotFoundReason::Folder,
                Some("Route not found") => NotFoundReason::Other,
                Some(m) if is_thing_not_found(m) => NotFoundReason::Item,
                _ => NotFoundReason::Other,
            }),
            409 => Self::Conflict(match message {
                Some("Account key is not active") => ConflictReason::AccountKeyNotActive,
                _ => ConflictReason::Other,
            }),
            429 => Self::RateLimited { retry_after },
            503 => Self::ServiceBusy { retry_after },
            status => Self::Server {
                status,
                code: code.and_then(kept_code),
            },
        }
    }
}

/// Fixed English; never a server message, field, code or id.
impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InsecureUrl => "the server address must use HTTPS",
            Self::InvalidInput(_) => "the request has an invalid value and was not sent",
            Self::Network(NetworkError::Connect) => "could not connect to the server",
            Self::Network(NetworkError::Timeout) => "the server took too long to answer",
            Self::Network(NetworkError::Tls) => "could not set up a secure connection",
            Self::Network(NetworkError::Io) => "the connection to the server failed",
            Self::Network(NetworkError::TooLarge) => "the server's answer is too large",
            Self::Network(NetworkError::Cancelled) => "the request was cancelled",
            Self::RateLimited { .. } => "too many requests; try again later",
            Self::ServiceBusy { .. } => "the server is busy; try again shortly",
            Self::Unauthorized(AuthFailure::TokenExpired) => "the session token expired",
            Self::Unauthorized(AuthFailure::TokenInvalid) => "the session token is invalid",
            Self::Unauthorized(AuthFailure::TokenRevoked) => "the session was signed out",
            Self::Unauthorized(AuthFailure::InvalidCredentials) => "wrong email or password",
            Self::Unauthorized(AuthFailure::InvalidTwoFactorCode) => {
                "wrong two-factor authentication code"
            }
            Self::Unauthorized(AuthFailure::EmailNotVerified) => {
                "the email address is not verified"
            }
            Self::Unauthorized(AuthFailure::InvalidRefreshToken) => "the session has expired",
            Self::Unauthorized(AuthFailure::Other) => "not signed in",
            Self::Forbidden(reason) => forbidden_text(*reason),
            Self::NotFound(NotFoundReason::Item) => "the item no longer exists",
            Self::NotFound(NotFoundReason::Folder) => "the folder no longer exists",
            Self::NotFound(NotFoundReason::Other) => "not found",
            Self::Conflict(reason) => conflict_text(*reason),
            Self::Validation { .. } => "the server rejected the request as invalid",
            Self::DuplicateUrl { .. } => "this link is already saved",
            Self::Server { .. } => "the server could not handle the request",
            Self::Decode => "the server's answer could not be read",
            Self::Unsupported => "this app is too old for the server's answer; update the app",
            Self::SessionEnded => "the session has ended; sign in again",
            Self::TokenStore => "could not save the session",
            Self::Crypto(CryptoError::ParamsOutOfRange) => {
                "the server asked for sign-in settings this app does not accept"
            }
            Self::Crypto(CryptoError::OutOfMemory) => {
                "not enough memory to check the password; try again"
            }
            Self::Crypto(CryptoError::PasswordTooLong) => "the password is too long",
            Self::Crypto(CryptoError::Unavailable) => "could not check the password; try again",
            Self::Crypto(_) => "the server's sign-in settings could not be read",
        })
    }
}

/// [`ApiError::Forbidden`]'s fixed text.
fn forbidden_text(reason: ForbiddenReason) -> &'static str {
    match reason {
        ForbiddenReason::DeviceApprovalRequired => "this device is waiting for approval",
        ForbiddenReason::EmailVerificationRequired => "the email address must be verified first",
        ForbiddenReason::DeviceRevoked => "this device has been revoked",
        ForbiddenReason::DeviceIdentityMismatch => {
            "this device's key does not match the one on record"
        }
        ForbiddenReason::Other => "the server refused the request",
    }
}

/// [`ApiError::Conflict`]'s fixed text.
fn conflict_text(reason: ConflictReason) -> &'static str {
    match reason {
        ConflictReason::SessionChanged => "the session changed during sign-in; sign in again",
        ConflictReason::IdempotencyInProgress => "the same request is still running",
        ConflictReason::DeviceIdentityChanged => "this device presented a new key",
        ConflictReason::DeviceRequestPending => {
            "another approval request for this device is pending"
        }
        ConflictReason::AccountKeyNotActive => "the account has no active account key",
        ConflictReason::VersionConflict => "the item changed on another device",
        ConflictReason::Other => "the request conflicts with the server's state",
    }
}

impl std::error::Error for ApiError {}

#[cfg(test)]
mod tests;
