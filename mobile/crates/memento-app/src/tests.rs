//! The shell's root driven through an `App` (no GPU), as a phone would show it, with
//! `TestNative` as the HTTPS plugin's platform half.

use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use framebind_core::plugin::{Outgoing, PluginError, Reader, TestNative, Writer};
use framebind_core::testing::AppCounts;
use framebind_core::{App, Edges, TextPainter};
use framebind_plugin_https::CHANNEL;
use framebind_text::Font;
use memento_core::api::{ApiError, NetworkError};

use crate::health::{self, CHECKING};
use crate::{NO_SERVER, app, base_url};

const FONT: &[u8] = include_bytes!("../../../../website/public/pdf-fonts/MPLUS1p-Regular.ttf");

/// The production host, the build value `API_HOST` the root takes.
const HOST: &str = "api.mementosite.me";

/// The base URL the root builds from [`HOST`].
const BASE: &str = "https://api.mementosite.me";

/// How long a test waits for the health worker before it fails instead of hanging; no answer
/// below takes it.
const HANG_GUARD: Duration = Duration::from_secs(10);

/// What the platform half answers: the closure `TestNative::answer` takes.
type Answer = fn(u32, &[u8]) -> Result<Vec<u8>, PluginError>;

/// A reply with `status`, no kept header value and an empty body (the plugin's wire,
/// version 1, with the adapter's two kept names).
fn reply(status: u32) -> Vec<u8> {
    let mut w = Writer::new();
    w.u8(1).u32(status).list_len(2);
    w.none();
    w.none();
    w.bytes(b"");
    w.finish()
}

/// The platform half answering every call 200.
fn answers_200(_: u32, _: &[u8]) -> Result<Vec<u8>, PluginError> {
    Ok(reply(200))
}

/// The platform half failing every call with code 1, a connect failure.
fn fails_to_connect(_: u32, _: &[u8]) -> Result<Vec<u8>, PluginError> {
    Err(PluginError::Plugin {
        code: 1,
        message: "a fixed message".to_owned(),
    })
}

/// A 1080 x 2400 px phone at 2.75 px per dp, with a status bar and a navigation bar, running a
/// build with a server set whose `/health` answers 200, delivered before the first frame.
fn phone() -> App {
    let (mut app, _) = phone_answering(Some(HOST.to_owned()), answers_200);
    wait_for_the_value(&mut app);
    app
}

/// The phone of [`phone`], running a build with `api_host` and no request made yet.
fn phone_with(api_host: Option<String>) -> App {
    phone_answering(api_host, answers_200).0
}

/// The phone of [`phone`], running a build with `api_host`, with `TestNative` answering the
/// HTTPS channel with `answer`. Nothing is delivered yet: the health worker starts at the first
/// delivery, after the native side is set, as on the Android host.
fn phone_answering(api_host: Option<String>, answer: Answer) -> (App, Arc<TestNative>) {
    let painter =
        TextPainter::new(Font::from_bytes(FONT.to_vec(), 0).expect("fixture font parses"));
    let mut app = App::new(painter, move || app(api_host.as_deref()));
    app.set_viewport(1080, 2400, 2.75);
    app.set_safe_area(Edges {
        top: 24.0,
        bottom: 48.0,
        ..Edges::default()
    });
    let native = TestNative::install_with(&mut app, |native| {
        native.answer(CHANNEL.name(), answer);
    });
    (app, native)
}

/// Sets a wake hook that tells the test of each value sent to the UI thread; set while a value
/// waits, it is called at once.
fn wake_channel(app: &mut App) -> Receiver<()> {
    let (tx, rx) = mpsc::channel();
    let tx = Mutex::new(tx);
    app.set_wake(Arc::new(move || {
        let tx = tx.lock().unwrap_or_else(PoisonError::into_inner);
        // The test may have failed and dropped the receiver: nothing is left to tell.
        let _ = tx.send(());
    }));
    rx
}

/// Starts the health worker (its start waits for the first delivery), waits for its value and
/// delivers it. The hook is set after that delivery, which took the start value: set earlier,
/// the waiting start value would wake it at once.
fn wait_for_the_value(app: &mut App) {
    assert!(app.deliver_plugin(), "the first delivery starts the worker");
    let woken = wake_channel(app);
    woken
        .recv_timeout(HANG_GUARD)
        .expect("the worker's value arrives within the hang guard");
    assert!(app.deliver_plugin(), "the worker's value is delivered");
}

/// The health line among `labels`, the words of a frame.
fn server_line(labels: &[String]) -> Option<&str> {
    labels
        .iter()
        .map(String::as_str)
        .find(|l| l.starts_with("Server:"))
}

#[test]
fn the_root_shows_the_app_name() {
    let mut app = phone();
    assert!(app.frame(0).is_some(), "the first frame draws the screen");
    let tree = app.accessibility_tree();
    let labels: Vec<Option<&str>> = tree.nodes.iter().map(|(_, n)| n.label()).collect();
    assert!(
        labels.contains(&Some("Memento")),
        "a node labelled \"Memento\" in {labels:?}"
    );
}

/// The words accessibility services read in the app's first frame: each node's label, and its
/// value (a plain text's words are its value).
fn labels_of(mut app: App) -> Vec<String> {
    assert!(app.frame(0).is_some(), "the first frame draws the screen");
    let tree = app.accessibility_tree();
    tree.nodes
        .iter()
        .flat_map(|(_, n)| [n.label(), n.value()])
        .flatten()
        .map(str::to_owned)
        .collect()
}

#[test]
fn the_root_without_a_server_says_so() {
    let labels = labels_of(phone_with(None));
    assert!(
        labels.iter().any(|l| l == NO_SERVER),
        "the no-server line in {labels:?}"
    );
    assert!(
        labels.iter().any(|l| l == "Memento"),
        "the app name in {labels:?}"
    );
}

#[test]
fn the_root_with_a_server_shows_no_warning() {
    let labels = labels_of(phone());
    assert!(
        !labels.iter().any(|l| l == NO_SERVER),
        "no no-server line in {labels:?}"
    );
}

#[test]
fn the_base_url_is_https_on_the_build_host() {
    assert_eq!(base_url(Some(HOST)).as_deref(), Some(BASE));
}

#[test]
fn a_build_without_a_host_has_no_base_url() {
    assert_eq!(base_url(None), None);
    assert_eq!(base_url(Some("")), None, "an empty value is no host");
}

#[test]
fn nothing_is_drawn_at_rest() {
    let mut app = phone();
    assert!(app.frame(0).is_some(), "the first frame draws the screen");
    assert!(
        app.frame(16_666_667).is_none(),
        "a frame at rest draws nothing"
    );
    assert_eq!(app.next_deadline_ns(), None, "no timer is pending at rest");
}

/// The phone's height in dp: 2400 px at 2.75 px per dp.
const PHONE_H_DP: f64 = 2400.0 / 2.75;

/// The app name's accessibility node: its id, and its top and bottom edges in dp (the
/// accessibility bounds are in dp here).
fn app_name(app: &mut App) -> (u64, f64, f64) {
    let tree = app.accessibility_tree();
    tree.nodes
        .iter()
        .find(|(_, n)| n.label() == Some("Memento"))
        .and_then(|(id, n)| n.bounds().map(|b| (id.0, b.y0, b.y1)))
        .expect("the app name has bounds")
}

/// The bottom edge of the server line's accessibility node, in dp.
fn server_line_bottom(app: &mut App) -> f64 {
    let tree = app.accessibility_tree();
    tree.nodes
        .iter()
        .find(|(_, n)| n.value().is_some_and(|v| v.starts_with("Server:")))
        .and_then(|(_, n)| n.bounds().map(|b| b.y1))
        .expect("the server line has bounds")
}

#[test]
fn the_root_pads_by_the_safe_area() {
    let mut app = phone();
    assert!(app.frame(0).is_some(), "the first frame draws the screen");
    let (_, top, _) = app_name(&mut app);
    let bottom = server_line_bottom(&mut app);
    assert!(top >= 24.0, "below the status bar: {top}");
    assert!(
        bottom <= PHONE_H_DP - 48.0,
        "above the navigation bar: {bottom}"
    );
    // The column of the name and the server line is centred in the room between the bars,
    // not in the whole screen.
    let middle = (top + bottom) / 2.0;
    let room_middle = (24.0 + PHONE_H_DP - 48.0) / 2.0;
    assert!(
        (middle - room_middle).abs() < 0.5,
        "centred between the bars: {middle} against {room_middle}"
    );
}

#[test]
fn the_root_paints_the_theme_background() {
    for dark in [false, true] {
        let mut app = phone();
        app.set_system_dark(dark);
        let frame = app.frame(0).expect("the first frame draws the screen");
        let background = framebind_widgets::default_theme(dark).colors.background;
        assert_eq!(
            frame.clear, background,
            "the theme's background, dark {dark}"
        );
    }
}

#[test]
fn new_bars_move_the_content_without_a_rebuild() {
    let mut app = phone();
    assert!(app.frame(0).is_some(), "the first frame draws the screen");
    let (id, top, _) = app_name(&mut app);
    let nodes = AppCounts::of(&app).live_reactive_nodes;
    // The status bar grows by 40 dp: the room between the bars, and its middle, move down
    // by 20 dp.
    app.set_safe_area(Edges {
        top: 64.0,
        bottom: 48.0,
        ..Edges::default()
    });
    assert!(app.frame(16_666_667).is_some(), "the new bars relay out");
    let (moved_id, moved_top, _) = app_name(&mut app);
    assert!(
        (moved_top - top - 20.0).abs() < 0.5,
        "moved: {top} to {moved_top}"
    );
    assert_eq!(moved_id, id, "the same node: nothing rebuilt");
    assert_eq!(
        AppCounts::of(&app).live_reactive_nodes,
        nodes,
        "no reactive node made"
    );
}

#[test]
fn the_screen_shows_the_status() {
    let labels = labels_of(phone());
    assert_eq!(server_line(&labels), Some("Server: 200"), "in {labels:?}");
}

#[test]
fn an_error_shows_the_connection_line() {
    let (mut app, _) = phone_answering(Some(HOST.to_owned()), fails_to_connect);
    wait_for_the_value(&mut app);
    let labels = labels_of(app);
    assert_eq!(
        server_line(&labels),
        Some(health::NO_CONNECTION),
        "in {labels:?}"
    );
}

#[test]
fn no_frame_at_rest_after_the_value() {
    let mut app = phone_with(Some(HOST.to_owned()));
    assert!(app.frame(0).is_some(), "the first frame draws the screen");
    // The worker started in that frame's delivery; its value wakes the host.
    let woken = wake_channel(&mut app);
    woken
        .recv_timeout(HANG_GUARD)
        .expect("the worker's value arrives within the hang guard");
    assert!(app.frame(16_666_667).is_some(), "the value is drawn");
    assert!(
        app.frame(33_333_334).is_none(),
        "a frame at rest after the value draws nothing"
    );
    assert_eq!(app.next_deadline_ns(), None, "no timer is pending at rest");
}

#[test]
fn the_line_shows_checking_before_the_value() {
    let labels = labels_of(phone_with(Some(HOST.to_owned())));
    assert_eq!(server_line(&labels), Some(CHECKING), "in {labels:?}");
}

#[test]
fn a_bad_host_shows_the_fixed_line() {
    let host = "bad_host.example";
    let labels = labels_of(phone_with(Some(host.to_owned())));
    assert_eq!(
        server_line(&labels),
        Some(health::BAD_SERVER),
        "in {labels:?}"
    );
    assert!(
        !labels.iter().any(|l| l.contains(host)),
        "no line names the host: {labels:?}"
    );
}

#[test]
fn each_error_kind_has_its_fixed_line() {
    let line = |error| health::line_for(Err(error));
    let network = ApiError::Network;
    assert_eq!(line(network(NetworkError::Connect)), health::NO_CONNECTION);
    assert_eq!(line(network(NetworkError::Timeout)), health::TIMED_OUT);
    assert_eq!(line(network(NetworkError::Tls)), health::NOT_SECURE);
    assert_eq!(line(network(NetworkError::Io)), health::FAILED);
    assert_eq!(line(network(NetworkError::TooLarge)), health::TOO_LARGE);
    assert_eq!(line(network(NetworkError::Cancelled)), health::STOPPED);
    assert_eq!(line(ApiError::InvalidInput("request")), health::REFUSED);
    assert_eq!(line(ApiError::Decode), health::FAILED);
    assert_eq!(health::line_for(Ok(503)), "Server: 503");
}

/// The host, port, method and path of a request on the plugin's wire, version 1.
fn sent_target(payload: &[u8]) -> (String, u32, u8, String) {
    let mut r = Reader::new(payload);
    assert_eq!(r.u8().expect("version"), 1);
    let host = r.str().expect("host").to_owned();
    let port = r.u32().expect("port");
    let method = r.u8().expect("method");
    let path = r.str().expect("path").to_owned();
    (host, port, method, path)
}

#[test]
fn the_request_is_get_health_on_the_host() {
    let (mut app, native) = phone_answering(Some(HOST.to_owned()), answers_200);
    wait_for_the_value(&mut app);
    let targets: Vec<_> = native
        .take()
        .iter()
        .filter_map(|message| match message {
            Outgoing::Call {
                channel: "framebind.https",
                payload,
                ..
            } => Some(sent_target(payload)),
            _ => None,
        })
        .collect();
    // 0 is GET on the wire.
    assert_eq!(targets, [(HOST.to_owned(), 443, 0, "/health".to_owned())]);
}

/// The vault's fields stay closed to the system's autofill (Framebind's D-SEC-24): a hint would
/// tell the user's autofill service that a form is open, and Android keeps each filled text in
/// the app's memory until the activity ends.
#[test]
fn no_screen_offers_a_field_to_autofill() {
    let mut app = phone();
    assert!(app.frame(0).is_some(), "the first frame draws the screen");
    let mut fields = Vec::new();
    app.autofill_fields(&mut fields);
    assert!(fields.is_empty(), "{} hinted fields", fields.len());

    // The screens of today have no text field, so the sources are read too.
    let sources = concat!(env!("CARGO_MANIFEST_DIR"), "/src");
    let hinted: Vec<_> = rust_files(sources.as_ref())
        .into_iter()
        .filter(|file| !file.ends_with("tests.rs"))
        .filter(|file| {
            let text = std::fs::read_to_string(file).expect("a source file is readable");
            text.contains("AutofillHint") || text.contains("autofill(")
        })
        .collect();
    assert!(hinted.is_empty(), "a field has a hint in {hinted:?}");
}

/// The Rust files in `folder` and below.
fn rust_files(folder: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(folder).expect("the folder is readable") {
        let path = entry.expect("an entry is readable").path();
        if path.is_dir() {
            found.extend(rust_files(&path));
        } else if path.extension().is_some_and(|e| e == "rs") {
            found.push(path);
        }
    }
    found
}
