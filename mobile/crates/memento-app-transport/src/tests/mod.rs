//! The adapter over `TestNative` as the platform half: what crosses the channel, and what
//! memento-core gets back for each reply and each error.

use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use framebind_core::BuildCx;
use framebind_core::plugin::{
    CancelToken, NativeSide, Outgoing, PluginError, Reader, TestNative, Writer,
};
use framebind_plugin_https::{CHANNEL, Https, HttpsConfig};
use framebind_test::TestApp;
use memento_core::api::{
    ApiConfig, ApiError, DeviceInfo, DeviceType, HttpRequest, HttpResponse, Method, NetworkError,
    Transport,
};

use crate::{PluginTransport, TransportControl};

mod errors;
mod logging;
mod parse;
mod transport;

/// How long a test waits for another thread before it fails instead of hanging; no call below
/// takes it.
const HANG_GUARD: Duration = Duration::from_secs(10);

/// The host every test's client allows and every test's base URL names.
const HOST: &str = "api.example.com";

/// What a platform half answers: the closure `TestNative::answer` takes.
type Answer = Box<dyn Fn(u32, &[u8]) -> Result<Vec<u8>, PluginError> + Send + Sync>;

/// An app whose client allows `HOST`, the transport over it for `base_url` with `token`, and
/// `TestNative` as the platform half, answering with `answer` when one is given.
struct Rig {
    app: TestApp,
    native: Arc<TestNative>,
    transport: Arc<PluginTransport>,
    control: TransportControl,
}

/// An app with a bare root.
fn app() -> TestApp {
    TestApp::new(|| |cx: &mut BuildCx| cx.element())
}

/// A client of `app` that allows `HOST`, with the default limits.
fn https_of(app: &mut TestApp) -> Https {
    let config = HttpsConfig {
        allowed_hosts: vec![HOST.to_owned()],
        ..HttpsConfig::default()
    };
    app.update(|| Https::new(config))
        .expect("an accepted configuration")
}

/// A transport on `https://api.example.com` in an app with no native side.
fn without_platform_half() -> (TestApp, PluginTransport) {
    let mut app = app();
    let https = https_of(&mut app);
    let (transport, _control) =
        PluginTransport::new(https, &api_config(&base()), CancelToken::new());
    (app, transport)
}

impl Rig {
    fn new(base_url: &str, token: CancelToken, answer: Option<Answer>) -> Rig {
        let mut app = app();
        let native = app.install_native(|native| {
            if let Some(answer) = answer {
                native.answer(CHANNEL.name(), answer);
            }
        });
        let https = https_of(&mut app);
        let (transport, control) = PluginTransport::new(https, &api_config(base_url), token);
        Rig {
            app,
            native,
            transport: Arc::new(transport),
            control,
        }
    }

    /// A rig on `https://api.example.com` whose platform half answers every call with `answer`.
    fn answering(
        answer: impl Fn(u32, &[u8]) -> Result<Vec<u8>, PluginError> + Send + Sync + 'static,
    ) -> Rig {
        Rig::new(&base(), CancelToken::new(), Some(Box::new(answer)))
    }

    /// Sends `request` on a worker thread (a blocking call on the UI thread trips a debug
    /// assertion); the result arrives on the receiver.
    fn send_on_worker(&self, request: HttpRequest) -> Receiver<Result<HttpResponse, ApiError>> {
        let transport = Arc::clone(&self.transport);
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            // The test may have failed and dropped the receiver: nothing is left to tell.
            let _ = tx.send(transport.send(request));
        });
        rx
    }

    /// `send_on_worker`, then its result.
    fn send(&self, request: HttpRequest) -> Result<HttpResponse, ApiError> {
        self.send_on_worker(request)
            .recv_timeout(HANG_GUARD)
            .expect("the call ends within the hang guard")
    }

    /// The decoded requests of every `Call` the platform half got since the last take, and
    /// the number of `Cancel`s.
    fn take_calls(&self) -> (Vec<Sent>, usize) {
        let mut calls = Vec::new();
        let mut cancels = 0;
        for message in self.native.take() {
            match &message {
                Outgoing::Call {
                    channel: "framebind.https",
                    sensitive: true,
                    payload,
                    ..
                } => calls.push(Sent::decode(payload)),
                Outgoing::Cancel {
                    channel: "framebind.https",
                    ..
                } => cancels += 1,
                other => panic!("unexpected {other:?}"),
            }
        }
        (calls, cancels)
    }

    /// Puts a native side in front of `TestNative` that tells the test of each message it
    /// gets, so a test knows a `Call` was handed over without polling.
    fn announce(&self) -> Receiver<()> {
        let (tx, rx) = mpsc::channel();
        let announcing = Announcing {
            native: Arc::clone(&self.native),
            sent: Mutex::new(tx),
        };
        self.app
            .app()
            .plugin_bridge()
            .set_native(Arc::new(announcing) as Arc<dyn NativeSide>);
        rx
    }
}

/// A native side that tells the test of each message, then hands it to `TestNative`.
struct Announcing {
    native: Arc<TestNative>,
    sent: Mutex<Sender<()>>,
}

impl NativeSide for Announcing {
    fn send(&self, message: Outgoing) {
        self.native.send(message);
        let sent = self.sent.lock().unwrap_or_else(PoisonError::into_inner);
        // The test may be gone: nothing is left to tell.
        let _ = sent.send(());
    }
}

/// One request as the platform half reads it (the plugin's wire, version 1).
#[derive(Debug)]
struct Sent {
    host: String,
    port: u32,
    method: u8,
    path: String,
    headers: Vec<(String, String)>,
    kept: Vec<String>,
    deadline_ms: u32,
    body: Option<Vec<u8>>,
}

impl Sent {
    fn decode(payload: &[u8]) -> Sent {
        let mut r = Reader::new(payload);
        assert_eq!(r.u8().expect("version"), 1);
        let host = r.str().expect("host").to_owned();
        let port = r.u32().expect("port");
        let method = r.u8().expect("method");
        let path = r.str().expect("path").to_owned();
        let count = r.list_len(8).expect("header count");
        let headers = (0..count)
            .map(|_| {
                let name = r.str().expect("header name").to_owned();
                let value = r.bytes().expect("header value");
                (name, String::from_utf8(value.to_vec()).expect("ASCII"))
            })
            .collect();
        let count = r.list_len(4).expect("kept count");
        let kept = (0..count)
            .map(|_| r.str().expect("kept name").to_owned())
            .collect();
        let _connect_ms = r.u32().expect("connect bound");
        let deadline_ms = r.u32().expect("deadline");
        let _body_cap = r.u32().expect("body cap");
        let body = r
            .option()
            .expect("body option")
            .then(|| r.bytes().expect("body").to_vec());
        r.finish().expect("nothing after the body");
        Sent {
            host,
            port,
            method,
            path,
            headers,
            kept,
            deadline_ms,
            body,
        }
    }

    /// The value of the header `name`, ASCII case-insensitive.
    fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(seen, _)| seen.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
    }
}

/// `https://api.example.com`.
fn base() -> String {
    format!("https://{HOST}")
}

/// A configuration for `base_url` with a fixed Android device.
fn api_config(base_url: &str) -> ApiConfig {
    let device = DeviceInfo::new("android-test", "Test phone", DeviceType::Mobile, None)
        .expect("a valid device");
    ApiConfig::new(base_url, device).expect("a valid base URL")
}

/// A reply with `status`, the kept values in the adapter's order (`Retry-After`, then
/// `Idempotent-Replayed`) and `body`.
fn reply(status: u32, retry_after: Option<&str>, replayed: Option<&str>, body: &[u8]) -> Vec<u8> {
    let mut w = Writer::new();
    w.u8(1).u32(status).list_len(2);
    for value in [retry_after, replayed] {
        match value {
            None => w.none(),
            Some(value) => w.some().str(value),
        };
    }
    w.bytes(body);
    w.finish()
}

/// A `GET` with no header and no body.
fn get(path: &str) -> HttpRequest {
    HttpRequest::new(Method::Get, path)
}

/// `result` reduced to its error, for comparisons; a response fails the test.
fn error_of(result: Result<HttpResponse, ApiError>) -> ApiError {
    result.expect_err("an error")
}

/// `ApiError::Network(kind)`.
fn network(kind: NetworkError) -> ApiError {
    ApiError::Network(kind)
}
