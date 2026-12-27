import dev.framebind.gradle.AppManifest
import dev.framebind.gradle.FailureMessage
import org.jetbrains.kotlin.gradle.dsl.JvmTarget

plugins {
    id("dev.framebind.app")
}

// The app's manifest sits beside the Gradle project, not in this module's folder.
framebindApp {
    manifest.set(file("../../framebind-app.properties"))
}

android {
    namespace = "me.mementosite.app"
    compileSdk = 36

    defaultConfig {
        minSdk = 30
        targetSdk = 36
        versionCode = 1
        versionName = "0.1.0"
    }

    buildTypes {
        // The manifest's android:memtagMode; see the comment there.
        debug {
            manifestPlaceholders["framebindMemtag"] = "sync"
        }
        release {
            manifestPlaceholders["framebindMemtag"] = "async"
            // Debug-signed so the release build can be installed locally for measuring. Store
            // signing is the maintainer's.
            signingConfig = signingConfigs.getByName("debug")
            isMinifyEnabled = true
            proguardFiles(
                getDefaultProguardFile("proguard-android-optimize.txt"),
                "proguard-rules.pro",
            )
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
}

kotlin {
    compilerOptions {
        jvmTarget.set(JvmTarget.JVM_17)
    }
}

// NetworkSecurityConfigTest reads the app's network security config. Declared as an input, an
// edit of the file runs the unit tests again instead of leaving them up to date.
tasks.withType<Test>().configureEach {
    inputs.file(layout.projectDirectory.file("src/main/res/xml/network_security_config.xml"))
        .withPropertyName("networkSecurityConfig")
        .withPathSensitivity(PathSensitivity.RELATIVE)
}

/**
 * The host a release build talks to. Both halves take it from the manifest's app.env.API_HOST:
 * Rust as its base URL, HttpsPlugin as its one allowed host. The framework's plugin cannot know
 * an app's host, so the app's own build checks it.
 */
object ReleaseHost {
    const val KEY = "app.env.API_HOST"
    const val PRODUCTION = "api.mementosite.me"

    /**
     * What is wrong with [host] for a release build, as the plugin's failure form for [manifest],
     * or null when it is the production host. The message names the key, never the value: a
     * build log has no reason to repeat a build value.
     */
    fun problem(manifest: File, host: String?): String? = when (host) {
        PRODUCTION -> null
        null -> FailureMessage.of(manifest, KEY, "a release build needs the key")
        else -> FailureMessage.of(manifest, KEY, "a release build allows the production host only")
    }
}

/** checkReleaseHost: fails a release build whose manifest names another host, or none. */
abstract class CheckReleaseHost : DefaultTask() {
    @get:InputFile
    @get:PathSensitive(PathSensitivity.ABSOLUTE)
    abstract val manifest: RegularFileProperty

    @TaskAction
    fun check() {
        val file = manifest.get().asFile
        // The plugin's own reader, so the check sees the value the build hands Cargo and
        // BuildConfig; read when the task runs, so the value is not kept in Gradle's caches.
        val host = AppManifest.read(file).env["API_HOST"]
        ReleaseHost.problem(file, host)?.let { throw GradleException(it) }
    }
}

val checkReleaseHost = tasks.register<CheckReleaseHost>("checkReleaseHost") {
    manifest.set(framebindApp.manifest)
}
// Every release task (APK, bundle, install) starts with preReleaseBuild.
tasks.configureEach {
    if (name == "preReleaseBuild") dependsOn(checkReleaseHost)
}

/**
 * testReleaseHostCheck: the release-host check against the hosts a manifest can hold. The unit
 * tests depend on it, since a build file's code has no place in the module's JVM tests.
 */
val testReleaseHostCheck = tasks.register("testReleaseHostCheck") {
    val manifest = framebindApp.manifest.get().asFile
    doLast {
        check(ReleaseHost.problem(manifest, ReleaseHost.PRODUCTION) == null) {
            "the production host passes"
        }
        val refused = listOf(null, "", "staging.mementosite.me", "API.MEMENTOSITE.ME")
        refused.forEachIndexed { case, host ->
            val message = ReleaseHost.problem(manifest, host)
            checkNotNull(message) { "a release build refuses refused host $case" }
            check(message.contains(ReleaseHost.KEY)) { "the failure names the key" }
            check(host.isNullOrEmpty() || !message.contains(host)) {
                "the failure never names the value"
            }
        }
    }
}
tasks.withType<Test>().configureEach {
    dependsOn(testReleaseHostCheck)
}

dependencies {
    // HostActivity and the JNI bridge; `mobile/crates/memento-app-android` is the native side.
    implementation(project(":host"))
    // The framework's HTTPS plugin, the Kotlin half MainActivity lists; its Rust half is the
    // crate framebind-plugin-https, which memento-app depends on.
    implementation(project(":plugin-https"))
    // The version :host tests with; the unit tests the plugin generates need it.
    testImplementation("junit:junit:4.13.2")
}
