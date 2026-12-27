#![forbid(unsafe_code)]
//! The first-party Memento app's views, built on Framebind. Today the shell of milestone 2.5:
//! one screen that shows the app's name and the server's answer to `GET /health`. The root takes
//! the API's base URL from the build; the requests go through the framework's HTTPS plugin
//! (`framebind-plugin-https`), whose Kotlin half the app registers.

mod health;

use framebind_core::{Align, Justify, View};
use framebind_widgets::{ColorRole, TypeRole, column, text};

/// The line a build without a server shows, in place of any screen that needs the API.
pub const NO_SERVER: &str = "This build has no server set";

/// The API's base URL for the build value `API_HOST`: `https://<host>`, or `None` when the build
/// has no host (a Cargo build outside Gradle, which hands the manifest's `app.env.API_HOST` to
/// Cargo, or an empty value).
pub fn base_url(host: Option<&str>) -> Option<String> {
    host.filter(|host| !host.is_empty())
        .map(|host| format!("https://{host}"))
}

/// The app's root for the build value `API_HOST`: one screen inside the safe area, on the
/// theme's background, with the app's name centred in the title style. With a host, the line
/// below the name shows the server's answer to `GET /health`; without one (see [`base_url`]) it
/// says the build has no server, and builds nothing that talks to the API. The view keeps
/// nothing of `api_host` (`use<>`): the host is copied into the client as the build runs.
pub fn app(api_host: Option<&str>) -> impl View + use<> {
    let name = || text("Memento").style(TypeRole::Title);
    let screen = match api_host.zip(base_url(api_host)) {
        Some((host, base_url)) => column((name(), health::server_line(host, &base_url))),
        None => column((name(), text(NO_SERVER).style(TypeRole::Body))),
    };
    screen
        .align(Align::Center)
        .justify(Justify::Center)
        .safe_area()
        .background(ColorRole::Background)
}

#[cfg(test)]
mod tests;
