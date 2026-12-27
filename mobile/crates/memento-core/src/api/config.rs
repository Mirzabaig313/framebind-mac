//! Where the client connects and which device it is.

use super::ApiError;

/// The backend to talk to and this device's identity. Built only by [`ApiConfig::new`], so
/// the base URL is always one the client may use.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiConfig {
    base_url: String,
    device: DeviceInfo,
}

/// This device as the backend records it. Built only by [`DeviceInfo::new`], so the id and
/// name are always ones the backend accepts. `device_id` is stable for the installation (see
/// [`super::new_device_id`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceInfo {
    device_id: String,
    device_name: String,
    device_type: DeviceType,
    platform: Option<String>,
}

/// What kind of client this is. It is sent as `deviceType` on sign-in and on a device
/// approval request, and names the platform in the `User-Agent`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DeviceType {
    /// The Android app: `deviceType: "mobile"`, `User-Agent: Memento/android/<version>`,
    /// device ids `android-<uuid>`.
    Mobile,
    /// The desktop app and the CLI: `deviceType: "desktop"`,
    /// `User-Agent: Memento/desktop/<version>`, device ids `desktop-<uuid>`.
    Desktop,
}

impl DeviceType {
    /// The `deviceType` the sign-in and device-approval routes take.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Mobile => "mobile",
            Self::Desktop => "desktop",
        }
    }

    /// The platform part of the `User-Agent` and the prefix of a new device id.
    pub(crate) fn platform_tag(self) -> &'static str {
        match self {
            Self::Mobile => "android",
            Self::Desktop => "desktop",
        }
    }
}

/// The device-authorization routes cap ids at 128 characters.
const MAX_DEVICE_ID_LEN: usize = 128;

impl ApiConfig {
    /// Checks the base URL and drops one trailing `/` from it. Accepted: `https://` with a
    /// host, an optional port and an optional path prefix, and no user info, query, fragment,
    /// backslash, whitespace or control characters; with `loopback-http`, also `http://` to
    /// exactly `127.0.0.1`, `[::1]` or `localhost`. Any other `http://` URL or scheme is
    /// [`ApiError::InsecureUrl`]; a malformed one is `InvalidInput("base_url")`.
    pub fn new(base_url: &str, device: DeviceInfo) -> Result<Self, ApiError> {
        let base_url = check_base_url(base_url)?.to_owned();
        Ok(Self { base_url, device })
    }

    /// `https://host[:port][/prefix]` (or loopback `http://` with `loopback-http`), no trailing
    /// `/`.
    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    pub fn device(&self) -> &DeviceInfo {
        &self.device
    }
}

impl DeviceInfo {
    /// - `device_id`: `[A-Za-z0-9._:-]{1,128}`, else `InvalidInput("device_id")`;
    /// - `device_name`: shown to the user on their other devices, for example
    ///   `Pixel 9 · Android`; not blank, else `InvalidInput("device_name")`;
    /// - `device_type`: [`DeviceType::Mobile`] on Android;
    /// - `platform`: sent with a device approval request, for example `android`.
    pub fn new(
        device_id: impl Into<String>,
        device_name: impl Into<String>,
        device_type: DeviceType,
        platform: Option<String>,
    ) -> Result<Self, ApiError> {
        let device_id = device_id.into();
        let device_name = device_name.into();
        if !is_valid_device_id(&device_id) {
            return Err(ApiError::InvalidInput("device_id"));
        }
        if device_name.trim().is_empty() {
            return Err(ApiError::InvalidInput("device_name"));
        }
        Ok(Self {
            device_id,
            device_name,
            device_type,
            platform,
        })
    }

    pub fn device_id(&self) -> &str {
        &self.device_id
    }

    pub fn device_name(&self) -> &str {
        &self.device_name
    }

    pub fn device_type(&self) -> DeviceType {
        self.device_type
    }

    pub fn platform(&self) -> Option<&str> {
        self.platform.as_deref()
    }
}

/// The base URL without its trailing `/`, if it is one the client may use.
///
/// - `https://` with a host, an optional port and an optional path prefix;
/// - with the `loopback-http` feature only, `http://` to exactly `127.0.0.1`, `[::1]` or
///   `localhost`;
/// - no user info, query, fragment, backslash, whitespace or control characters.
///
/// Any other `http://` URL, or another scheme, is [`ApiError::InsecureUrl`]; a malformed one
/// is [`ApiError::InvalidInput`].
pub(crate) fn check_base_url(base_url: &str) -> Result<&str, ApiError> {
    const MALFORMED: ApiError = ApiError::InvalidInput("base_url");

    let url = base_url.strip_suffix('/').unwrap_or(base_url);
    if url.bytes().any(|b| {
        b.is_ascii_control() || b.is_ascii_whitespace() || matches!(b, b'@' | b'?' | b'#' | b'\\')
    }) {
        return Err(MALFORMED);
    }
    let (scheme, rest) = url.split_once("://").ok_or(MALFORMED)?;
    let authority = rest
        .split_once('/')
        .map_or(rest, |(authority, _)| authority);

    let (host, port) = if let Some(after_bracket) = authority.strip_prefix('[') {
        let (inner, after) = after_bracket.split_once(']').ok_or(MALFORMED)?;
        (&authority[..inner.len() + 2], after)
    } else {
        match authority.find(':') {
            Some(i) => (&authority[..i], &authority[i..]),
            None => (authority, ""),
        }
    };
    if host.is_empty() || host == "[]" {
        return Err(MALFORMED);
    }
    if !port.is_empty() {
        let digits = port.strip_prefix(':').ok_or(MALFORMED)?;
        if digits.is_empty() || digits.len() > 5 || !digits.bytes().all(|b| b.is_ascii_digit()) {
            return Err(MALFORMED);
        }
    }

    if scheme.eq_ignore_ascii_case("https") {
        return Ok(url);
    }
    let loopback = host == "127.0.0.1" || host == "[::1]" || host.eq_ignore_ascii_case("localhost");
    if cfg!(feature = "loopback-http") && scheme.eq_ignore_ascii_case("http") && loopback {
        return Ok(url);
    }
    Err(ApiError::InsecureUrl)
}

/// `[A-Za-z0-9._:-]{1,128}`: what the device-authorization routes and the OAuth state accept.
pub(crate) fn is_valid_device_id(id: &str) -> bool {
    (1..=MAX_DEVICE_ID_LEN).contains(&id.len())
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b':' | b'-'))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn device() -> DeviceInfo {
        DeviceInfo::new(
            "android-0f8e2c4a-1b3d-4e5f-8a9b-0c1d2e3f4a5b",
            "Pixel 9 · Android",
            DeviceType::Mobile,
            Some("android".to_owned()),
        )
        .unwrap()
    }

    fn base(url: &str) -> Result<String, ApiError> {
        ApiConfig::new(url, device()).map(|c| c.base_url().to_owned())
    }

    #[test]
    fn accepts_https() {
        assert_eq!(
            base("https://api.mementosite.me").as_deref(),
            Ok("https://api.mementosite.me")
        );
        assert_eq!(
            base("https://api.mementosite.me/").as_deref(),
            Ok("https://api.mementosite.me")
        );
        assert_eq!(
            base("HTTPS://api.example.com:8443/prefix").as_deref(),
            Ok("HTTPS://api.example.com:8443/prefix")
        );
    }

    #[test]
    fn rejects_http_non_loopback() {
        for url in [
            "http://api.mementosite.me",
            "http://10.0.2.2:50001",
            "http://192.168.1.10",
            // Look-alikes of the loopback names.
            "http://127.0.0.1.example.com",
            "http://localhost.example.com",
            "http://127.0.0.2",
            "http://[::2]",
            "ftp://api.mementosite.me",
            "ws://localhost",
        ] {
            assert_eq!(base(url), Err(ApiError::InsecureUrl), "{url}");
        }
    }

    #[test]
    fn rejects_malformed_urls() {
        for url in [
            "",
            "api.mementosite.me",
            "https://",
            "https:///path",
            "https://user@api.mementosite.me",
            "http://127.0.0.1@example.com",
            "https://api.mementosite.me?x=1",
            "https://api.mementosite.me#frag",
            "https://api.mementosite.me/a b",
            "https://api.mementosite.me\\evil",
            "https://api.mementosite.me:port",
            "https://api.mementosite.me:",
            "https://[::1",
            "https://api.mementosite.me\n",
        ] {
            assert_eq!(
                base(url),
                Err(ApiError::InvalidInput("base_url")),
                "{url:?}"
            );
        }
    }

    #[test]
    fn allows_http_loopback_only_with_feature() {
        for url in [
            "http://127.0.0.1:50001",
            "http://[::1]:50001",
            "http://localhost:50001",
            "http://LOCALHOST",
        ] {
            if cfg!(feature = "loopback-http") {
                assert!(base(url).is_ok(), "{url}");
            } else {
                assert_eq!(base(url), Err(ApiError::InsecureUrl), "{url}");
            }
        }
    }

    #[test]
    fn checks_device_id_and_name() {
        let new = |id: &str, name: &str| DeviceInfo::new(id, name, DeviceType::Mobile, None);
        assert_eq!(
            new("has space", "n"),
            Err(ApiError::InvalidInput("device_id"))
        );
        assert_eq!(new("", "n"), Err(ApiError::InvalidInput("device_id")));
        assert_eq!(
            new(&"a".repeat(129), "n"),
            Err(ApiError::InvalidInput("device_id"))
        );
        assert!(new(&"a".repeat(128), "n").is_ok());
        assert!(new("Ab0._:-", "n").is_ok());
        assert_eq!(new("ok", " "), Err(ApiError::InvalidInput("device_name")));
        let device = DeviceInfo::new(
            "ok",
            "Phone",
            DeviceType::Mobile,
            Some("android".to_owned()),
        )
        .unwrap();
        assert_eq!(
            (
                device.device_id(),
                device.device_name(),
                device.device_type(),
                device.platform()
            ),
            ("ok", "Phone", DeviceType::Mobile, Some("android"))
        );
        let desktop = DeviceInfo::new("desktop-1", "Laptop", DeviceType::Desktop, None).unwrap();
        assert_eq!(desktop.device_type(), DeviceType::Desktop);
        assert_eq!(DeviceType::Mobile.as_str(), "mobile");
        assert_eq!(DeviceType::Desktop.as_str(), "desktop");
        let config = ApiConfig::new("https://a.example/", device.clone()).unwrap();
        assert_eq!(config.base_url(), "https://a.example");
        assert_eq!(config.device(), &device);
    }
}
