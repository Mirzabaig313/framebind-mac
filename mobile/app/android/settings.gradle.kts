// The first-party app's own Gradle project, built with the framework's wrapper:
// `../../../framebind/android/gradlew -p .` (or `framebind/scripts/build-android.sh --app mobile/app`)
// It is a second Gradle root beside the framework's (framebind/android), so its dependencies are not
// covered by framebind/android/gradle/verification-metadata.xml.
//
// The framework's folder is named twice: pluginManagement is evaluated apart from the rest of this
// file, so one variable cannot serve both the build logic and :host.
pluginManagement {
    // The framework's build logic: the plugin dev.framebind.app, which builds the app's module and
    // brings AGP to every module of this root.
    includeBuild("../../../framebind/android/build-logic")
    repositories {
        google()
        mavenCentral()
        gradlePluginPortal()
    }
}

dependencyResolutionManagement {
    repositoriesMode.set(RepositoriesMode.FAIL_ON_PROJECT_REPOS)
    repositories {
        google()
        mavenCentral()
    }
}

rootProject.name = "memento-app"
include(":app")
// HostActivity and the JNI bridge, from the framework's folder; build.gradle.kts moves :host's
// build folder into this root.
include(":host")
project(":host").projectDir = file("../../../framebind/android/host")
// The framework's HTTPS plugin, the app's network stack: its Kotlin half lives beside its Rust half
// in framebind/plugins/https; build.gradle.kts moves its build folder into this root as :host's.
include(":plugin-https")
project(":plugin-https").projectDir = file("../../../framebind/plugins/https/android")
