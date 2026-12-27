//! The proof screen's line: the server's answer to `GET /health`, sent through the framework's
//! HTTPS plugin by `memento-app-transport`, the first request the app makes on a phone.
//!
//! The root makes the plugin's client on the UI thread. A worker thread of its own sends the
//! request with a cancel token of its own, and its one value reaches the line through a
//! [`ui_channel`]. Every line is fixed text or a status number: no host, path, header or body
//! appears in one, and nothing is logged.

use std::thread;

use framebind_core::plugin::CancelToken;
use framebind_core::{Signal, UiSender, on_cleanup, signal, ui_channel};
use framebind_plugin_https::{Https, HttpsConfig};
use framebind_widgets::{Text, TypeRole, text};
use memento_app_transport::PluginTransport;
use memento_core::api::{
    ApiConfig, ApiError, DeviceInfo, DeviceType, HttpRequest, Method, NetworkError, Transport,
};

/// The line before the answer arrives.
pub(crate) const CHECKING: &str = "Server: checking";
/// The build's server address is not one the plugin or the API client accepts.
pub(crate) const BAD_SERVER: &str = "Server: this build's server address is not valid";
/// The request could not start: no worker thread, or the app's queue refused the start.
pub(crate) const NOT_STARTED: &str = "Server: the check could not start";
/// DNS failed, or the connection was refused or dropped while connecting.
pub(crate) const NO_CONNECTION: &str = "Server: no connection";
/// The connect bound or the deadline ran out.
pub(crate) const TIMED_OUT: &str = "Server: no answer in time";
/// The TLS handshake failed, or the platform is set up to store responses.
pub(crate) const NOT_SECURE: &str = "Server: the secure connection failed";
/// The answer's body is over the cap.
pub(crate) const TOO_LARGE: &str = "Server: the answer is too large";
/// The request was cancelled, or the host went away.
pub(crate) const STOPPED: &str = "Server: the check was stopped";
/// The plugin refused the request before sending it.
pub(crate) const REFUSED: &str = "Server: the request was refused";
/// Any other failure: the connection broke mid-request, or the reply did not decode.
pub(crate) const FAILED: &str = "Server: the connection failed";

/// The path the check asks for: the backend's health route, which needs no session.
const HEALTH_PATH: &str = "/health";

/// The device the API configuration names. `GET /health` sends no device field, so a fixed one
/// serves; the session's real device comes with sign-in.
const DEVICE_ID: &str = "android-health-check";
const DEVICE_NAME: &str = "Memento for Android";

/// The worker thread's name, as a thread dump shows it.
const WORKER_NAME: &str = "memento-health";

/// What the worker needs: the plugin's client, the API configuration, its token, and the
/// sender to the line.
struct Job {
    https: Https,
    config: ApiConfig,
    token: CancelToken,
    to_line: UiSender<String>,
}

/// UI thread, inside the runtime: the server line for the build value `API_HOST`, `host`, the
/// plugin's one allowed host, and `base_url`, which [`base_url`](crate::base_url) builds from
/// it. It shows [`CHECKING`] until the worker's value, or a fixed line at once when the check
/// cannot start.
pub(crate) fn server_line(host: &str, base_url: &str) -> Text {
    let line = signal(String::from(CHECKING));
    if let Err(fixed) = start(host, base_url, line) {
        line.set(fixed.to_owned());
    }
    text(move || line.get()).style(TypeRole::Body)
}

/// Makes the client and the channels, and queues the worker's start; the fixed line when one of
/// them fails.
fn start(host: &str, base_url: &str, line: Signal<String>) -> Result<(), &'static str> {
    let job = job_for(host, base_url, line)?;
    let token = job.token.clone();
    // The worker ends with the screen: a cancelled token ends its call at once.
    on_cleanup(move || token.cancel());
    let mut job = Some(job);
    let start = ui_channel(move |()| {
        if let Some(job) = job.take()
            && spawn_worker(job).is_err()
        {
            line.set(NOT_STARTED.to_owned());
        }
    });
    // Run at the first delivery, after the host has set its native side: a blocking call made
    // while the root is built finds none and fails at once.
    start.send(()).map_err(|_| NOT_STARTED)
}

/// The worker's job for `host` and `base_url`, whose value sets `line`.
fn job_for(host: &str, base_url: &str, line: Signal<String>) -> Result<Job, &'static str> {
    let https = Https::new(HttpsConfig {
        allowed_hosts: vec![host.to_owned()],
        ..HttpsConfig::default()
    })
    .map_err(|_| BAD_SERVER)?;
    let device = DeviceInfo::new(DEVICE_ID, DEVICE_NAME, DeviceType::Mobile, None).expect(
        "fixed constants are valid: the id matches [A-Za-z0-9._:-]{1,128}, the name is not blank",
    );
    let config = ApiConfig::new(base_url, device).map_err(|_| BAD_SERVER)?;
    let to_line = ui_channel(move |value: String| line.set(value));
    Ok(Job {
        https,
        config,
        token: CancelToken::new(),
        to_line,
    })
}

/// Starts the one worker thread, which sends the request, sends its line and ends.
fn spawn_worker(job: Job) -> std::io::Result<()> {
    thread::Builder::new()
        .name(WORKER_NAME.to_owned())
        .spawn(move || {
            let Job {
                https,
                config,
                token,
                to_line,
            } = job;
            let (transport, _control) = PluginTransport::new(https, &config, token);
            let result = transport
                .send(HttpRequest::new(Method::Get, HEALTH_PATH))
                .map(|response| response.status);
            // Refused once the screen is gone or the app's queue is full: nothing is left to
            // show the line on.
            let _ = to_line.send(line_for(result));
        })
        .map(drop)
}

/// The line for a status, or the fixed line of an error's kind.
pub(crate) fn line_for(result: Result<u16, ApiError>) -> String {
    match result {
        Ok(status) => format!("Server: {status}"),
        Err(error) => error_line(&error).to_owned(),
    }
}

fn error_line(error: &ApiError) -> &'static str {
    match error {
        ApiError::Network(NetworkError::Connect) => NO_CONNECTION,
        ApiError::Network(NetworkError::Timeout) => TIMED_OUT,
        ApiError::Network(NetworkError::Tls) => NOT_SECURE,
        ApiError::Network(NetworkError::TooLarge) => TOO_LARGE,
        ApiError::Network(NetworkError::Cancelled) => STOPPED,
        ApiError::InvalidInput(_) | ApiError::InsecureUrl => REFUSED,
        _ => FAILED,
    }
}
