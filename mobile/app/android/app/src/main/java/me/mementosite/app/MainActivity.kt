package me.mementosite.app

import dev.framebind.host.HostActivity
import dev.framebind.plugin.https.HttpsPlugin

/** The Memento app, hosted by [HostActivity]; its Rust side is `crates/memento-app-android`. */
class MainActivity : HostActivity() {
    override val nativeLibrary = "memento_app_android"

    // Screenshots stay blocked (FLAG_SECURE) unless a local debug build opts in with
    // -Pframebind.allowScreenshots=true; a release build refuses that (app.allow-screenshots).
    override val allowScreenshots = BuildConfig.ALLOW_SCREENSHOTS

    // The app's network stack: requests reach only the API's host, the manifest's
    // app.env.API_HOST, which Rust builds its base URL from too. Two calls at once, so a
    // sign-out's teardown request does not wait behind a call stuck in a DNS lookup.
    override val plugins = listOf(HttpsPlugin(setOf(BuildConfig.API_HOST), concurrency = 2))
}
