plugins {
    id("com.android.application")
    id("com.chaquo.python")
    id("org.jetbrains.kotlin.android")
}

android {
    namespace = "com.privmitlab.mediax"
    compileSdk = 34

    // Version SSOT: read the repository-root VERSION file so the Android app
    // can never drift from the desktop builds. versionCode follows the same
    // formula as scripts/version.py (major * 10000 + minor * 100 + patch).
    val mediaxVersion: String = rootProject.file("../VERSION").readText().trim()

    defaultConfig {
        applicationId = "com.privmitlab.mediax"
        minSdk = 30            // Android 11+
        targetSdk = 34
        versionCode = {
            // Strip any prerelease suffix (e.g. "0.1.0-alpha.1" -> "0.1.0")
            val core = mediaxVersion.substringBefore("-")
            val (major, minor, patch) = core.split(".").map { it.toInt() }
            major * 10000 + minor * 100 + patch
        }()
        versionName = mediaxVersion

        ndk {
            // ARM64 primary; ARMv7 built too. Optional x86_64 for CI emulator screenshots.
            abiFilters += listOf("arm64-v8a", "armeabi-v7a")
            if (project.findProperty("includeX86_64") == "true") {
                abiFilters += "x86_64"
            }
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = false
            // Signing for release is configured in CI via environment
            // variables; local builds fall back to the debug key.
            signingConfig = signingConfigs.getByName("debug")
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    kotlinOptions {
        jvmTarget = "17"
    }
}

// Chaquopy: embed CPython 3.11 + pip-installed yt-dlp inside the APK.
// (Chaquopy 15+ replaced the legacy `python` block inside android.defaultConfig
// with this top-level `chaquopy` block — the old syntax is Groovy-only.)
chaquopy {
    defaultConfig {
        version = "3.11"
        // CI provides a compatible build interpreter via setup-python;
        // Chaquopy cannot compile bytecode with Python 3.14+.
        buildPython = listOf("python3")
        pip {
            install("yt-dlp")
        }
    }
}

dependencies {
    // FFmpeg on Android: ffmpeg-kit is discontinued upstream, so this
    // project executes a bundled static ffmpeg binary per ABI from
    // jniLibs (see ANDROID.md "FFmpeg on Android"). No Gradle dependency
    // is required for it.
    implementation("androidx.core:core-ktx:1.13.1")
    implementation("androidx.appcompat:appcompat:1.7.0")
    implementation("androidx.lifecycle:lifecycle-service:2.8.4")
    implementation("androidx.documentfile:documentfile:1.0.1")
}
