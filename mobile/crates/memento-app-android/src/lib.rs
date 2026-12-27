//! The first-party Memento app as an Android app: `framebind-android` hosts it, and this
//! library, which links the host and so exports its JNI entry points, is what the app's
//! `MainActivity` loads.

// API_HOST is the manifest's `app.env.API_HOST`, which the Gradle build hands to Cargo; Kotlin
// gets the same value as `BuildConfig.API_HOST`. Compiled in, so nothing changes the host at run
// time.
framebind_android::app!(|| framebind_android::AppConfig::new(|| {
    memento_app::app(option_env!("API_HOST"))
}));
