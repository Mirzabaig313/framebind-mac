//! Test doubles for the client: a scripted [`Transport`], a recording [`TokenSink`] and a
//! clock the test moves by hand.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use zeroize::Zeroizing;

use super::session::{Clock, RefreshToken, TokenSink};
use super::{
    ApiClient, ApiConfig, ApiError, DeviceInfo, DeviceType, HttpRequest, HttpResponse, Method,
    Transport,
};

/// One expected request and the answer to give it.
pub(crate) struct Step {
    method: Method,
    path: &'static str,
    /// The body's top-level keys, exactly (any order); `None` for no body.
    body_keys: Option<&'static [&'static str]>,
    reply: Result<HttpResponse, ApiError>,
    /// Runs while the request is "on the wire", before the reply is returned.
    during: Option<Box<dyn FnOnce() + Send>>,
}

impl Step {
    pub(crate) fn new(
        method: Method,
        path: &'static str,
        body_keys: Option<&'static [&'static str]>,
        reply: Result<HttpResponse, ApiError>,
    ) -> Self {
        Self {
            method,
            path,
            body_keys,
            reply,
            during: None,
        }
    }

    /// Runs `during` while this request is in flight (after it was sent, before its reply).
    pub(crate) fn during(mut self, during: impl FnOnce() + Send + 'static) -> Self {
        self.during = Some(Box::new(during));
        self
    }
}

/// What a request carried, as the test sees it.
#[derive(Debug, Clone)]
pub(crate) struct Sent {
    pub(crate) method: Method,
    pub(crate) path: String,
    /// The token after `Bearer `.
    pub(crate) bearer: Option<String>,
    pub(crate) idempotency_key: Option<String>,
    pub(crate) body: Option<serde_json::Value>,
    /// The body as text, to check what never appears in it.
    pub(crate) raw_body: String,
}

impl Sent {
    pub(crate) fn of_request(req: &HttpRequest) -> Self {
        let bearer = req
            .headers
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case("authorization"))
            .map(|(_, value)| {
                value
                    .strip_prefix("Bearer ")
                    .expect("Bearer scheme")
                    .to_owned()
            });
        let idempotency_key = req
            .headers
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case("idempotency-key"))
            .map(|(_, value)| value.to_string());
        let raw_body = req
            .body
            .as_ref()
            .map(|b| String::from_utf8(b.to_vec()).expect("UTF-8 body"))
            .unwrap_or_default();
        let body = req
            .body
            .as_ref()
            .map(|b| serde_json::from_slice(b).expect("JSON body"));
        Self {
            method: req.method,
            path: req.path_and_query.clone(),
            bearer,
            idempotency_key,
            body,
            raw_body,
        }
    }

    pub(crate) fn body_str(&self, key: &str) -> &str {
        self.body.as_ref().expect("body")[key]
            .as_str()
            .unwrap_or_else(|| panic!("{key} is not a string"))
    }
}

/// Answers requests from a script, in order, and panics on a request the script does not
/// expect (wrong method, path or body keys, or one too many).
#[derive(Clone, Default)]
pub(crate) struct ScriptedTransport {
    inner: Arc<Mutex<Scripted>>,
}

#[derive(Default)]
struct Scripted {
    steps: VecDeque<Step>,
    sent: Vec<Sent>,
}

impl ScriptedTransport {
    pub(crate) fn new(steps: impl IntoIterator<Item = Step>) -> Self {
        let t = Self::default();
        t.push(steps);
        t
    }

    pub(crate) fn push(&self, steps: impl IntoIterator<Item = Step>) {
        self.inner.lock().unwrap().steps.extend(steps);
    }

    pub(crate) fn sent(&self) -> Vec<Sent> {
        self.inner.lock().unwrap().sent.clone()
    }

    pub(crate) fn assert_done(&self) {
        let left = self.inner.lock().unwrap().steps.len();
        assert_eq!(left, 0, "{left} scripted requests were not sent");
    }
}

impl Transport for ScriptedTransport {
    fn send(&self, req: HttpRequest) -> Result<HttpResponse, ApiError> {
        let sent = Sent::of_request(&req);
        let mut inner = self.inner.lock().unwrap();
        let step = inner
            .steps
            .pop_front()
            .unwrap_or_else(|| panic!("unexpected request {:?} {}", sent.method, sent.path));
        assert_eq!(
            (sent.method, sent.path.as_str()),
            (step.method, step.path),
            "request out of script"
        );
        match (step.body_keys, &sent.body) {
            (None, None) => {}
            (Some(keys), Some(serde_json::Value::Object(map))) => {
                let mut got: Vec<&str> = map.keys().map(String::as_str).collect();
                let mut want = keys.to_vec();
                got.sort_unstable();
                want.sort_unstable();
                assert_eq!(got, want, "body keys of {}", step.path);
            }
            (want, got) => panic!("body of {}: want keys {want:?}, got {got:?}", step.path),
        }
        inner.sent.push(sent);
        drop(inner);
        if let Some(during) = step.during {
            during();
        }
        step.reply
    }
}

pub(crate) fn reply(status: u16, body: &str) -> Result<HttpResponse, ApiError> {
    Ok(HttpResponse {
        status,
        retry_after: None,
        idempotent_replayed: false,
        body: Zeroizing::new(body.as_bytes().to_vec()),
    })
}

/// The device of the client tests: `android-test`, `Test phone`, platform `android`.
pub(crate) fn test_config() -> ApiConfig {
    let device = DeviceInfo::new(
        "android-test",
        "Test phone",
        DeviceType::Mobile,
        Some("android".to_owned()),
    )
    .expect("device");
    ApiConfig::new("https://api.example.test", device).expect("config")
}

/// A client resumed from refresh token `r0` on `transport`. Its first authorized request
/// refreshes: script [`refresh_step`] before it.
pub(crate) fn resumed_client(transport: &ScriptedTransport) -> ApiClient {
    ApiClient::resume_with_clock(
        test_config(),
        Box::new(transport.clone()),
        Box::new(MemorySink::default()),
        RefreshToken::from_stored("r0".to_owned()),
        Arc::new(TestClock::new()),
    )
}

/// `POST /api/auth/refresh` answered with access token `a1` and refresh token `r1`.
pub(crate) fn refresh_step() -> Step {
    Step::new(
        Method::Post,
        "/api/auth/refresh",
        Some(&["refreshToken"]),
        reply(
            200,
            r#"{"message":"Token refreshed successfully","accessToken":"a1","refreshToken":"r1","expiresIn":900}"#,
        ),
    )
}

pub(crate) fn reply_retry_after(
    status: u16,
    body: &str,
    secs: u64,
) -> Result<HttpResponse, ApiError> {
    let mut resp = reply(status, body)?;
    resp.retry_after = Some(Duration::from_secs(secs));
    Ok(resp)
}

/// Remembers every stored token and counts clears; can be told to fail. With `events`, also
/// logs `store:<token>` there, so a test can order it against requests.
#[derive(Clone, Default)]
pub(crate) struct MemorySink {
    inner: Arc<SinkInner>,
}

#[derive(Default)]
struct SinkInner {
    stored: Mutex<Vec<String>>,
    clears: AtomicUsize,
    fail: AtomicBool,
    events: Mutex<Option<Arc<Mutex<Vec<String>>>>>,
    /// Runs once, inside `store_refresh_token`, when that token is stored.
    hook: Mutex<Option<(String, StoreHook)>>,
}

type StoreHook = Box<dyn FnOnce() + Send>;

impl MemorySink {
    pub(crate) fn stored(&self) -> Vec<String> {
        self.inner.stored.lock().unwrap().clone()
    }

    pub(crate) fn clears(&self) -> usize {
        self.inner.clears.load(Ordering::SeqCst)
    }

    pub(crate) fn set_failing(&self, fail: bool) {
        self.inner.fail.store(fail, Ordering::SeqCst);
    }

    pub(crate) fn log_to(&self, events: Arc<Mutex<Vec<String>>>) {
        *self.inner.events.lock().unwrap() = Some(events);
    }

    /// Runs `hook` inside the call that stores `token`, before it returns.
    pub(crate) fn on_store(&self, token: &str, hook: impl FnOnce() + Send + 'static) {
        *self.inner.hook.lock().unwrap() = Some((token.to_owned(), Box::new(hook)));
    }
}

impl TokenSink for MemorySink {
    fn store_refresh_token(&self, token: &RefreshToken) -> Result<(), ()> {
        if self.inner.fail.load(Ordering::SeqCst) {
            return Err(());
        }
        let hook = {
            let mut slot = self.inner.hook.lock().unwrap();
            match slot.as_ref() {
                Some((at, _)) if at == token.expose() => slot.take().map(|(_, hook)| hook),
                _ => None,
            }
        };
        if let Some(hook) = hook {
            hook();
        }
        if let Some(events) = self.inner.events.lock().unwrap().as_ref() {
            events
                .lock()
                .unwrap()
                .push(format!("store:{}", token.expose()));
        }
        self.inner
            .stored
            .lock()
            .unwrap()
            .push(token.expose().to_owned());
        Ok(())
    }

    fn clear(&self) {
        self.inner.clears.fetch_add(1, Ordering::SeqCst);
    }
}

/// A clock that moves only when the test says so. It starts at 1 hour, an arbitrary origin
/// with room to [`set_back`](Self::set_back).
#[derive(Clone)]
pub(crate) struct TestClock {
    now: Arc<Mutex<Duration>>,
}

impl TestClock {
    pub(crate) fn new() -> Self {
        Self {
            now: Arc::new(Mutex::new(Duration::from_secs(60 * 60))),
        }
    }

    pub(crate) fn advance(&self, by: Duration) {
        *self.now.lock().unwrap() += by;
    }

    /// Sets the clock back by `by`, as a clock that breaks [`Clock`]'s contract would.
    pub(crate) fn set_back(&self, by: Duration) {
        let mut now = self.now.lock().unwrap();
        *now = now.saturating_sub(by);
    }
}

impl Clock for TestClock {
    fn now(&self) -> Duration {
        *self.now.lock().unwrap()
    }
}
