// Everything that touches the OS or the network: monitor service, alerts, signaling, libwebrtc
// engine, pairing storage. The only module that depends on `core-bindings` (UniFFI).
import org.guardedsleep.buildlogic.coreHostLibDir

plugins {
    id("guardedsleep.android-library")
    // PublicLists.kt: the curated relay and STUN servers, generated from data/*.json.
    id("guardedsleep.public-lists")
    // Mutation testing, run only by `just mutants` (`:platform:pitestDebug`); not wired into check
    // or test.
    alias(libs.plugins.pitest)
}

// GS_SOUND=1 (Gradle property or environment) builds the dev-only sound classifier into the DEBUG
// variant (spike-sound-classification): the generated UniFFI Kotlin, the hand-written
// NativeSoundEngine and the Rust library per ABI, all produced by `scripts/core-build.sh`. Release
// never sees them; scripts/poc/release-check.sh asserts it. Both folders are git-ignored output.
val withSound =
    (providers.gradleProperty("GS_SOUND").orNull
            ?: providers.environmentVariable("GS_SOUND").orNull)
        .let { it == "1" }
// Plain Files: the Android SourceSet API rejects Providers. The folders are written before Gradle
// runs.
val soundOut = layout.buildDirectory.get().dir("generated/sound").asFile

android {
    namespace = "org.guardedsleep.app.platform"

    if (withSound) {
        sourceSets.getByName("debug") {
            kotlin.srcDir("src/sound/kotlin")
            kotlin.srcDir(File(soundOut, "kotlin"))
            jniLibs.srcDir(File(soundOut, "jniLibs"))
        }
    }

    buildFeatures { buildConfig = true }

    testOptions {
        // Notification text tests (Robolectric) read the contract module's string resources.
        unitTests.isIncludeAndroidResources = true
        unitTests.all {
            // Host build of the core (scripts/core-build.sh host); JNA loads it for the real
            // CoreLink in tests. AGP drops .so files from unit-test resources.
            it.systemProperty("jna.library.path", coreHostLibDir())
        }
    }
}

dependencies {
    implementation(project(":ui-contract"))
    implementation(project(":core-bindings"))
    implementation(libs.androidx.core.ktx)
    implementation(libs.webrtc.sdk)
    implementation(libs.okhttp)
    implementation(libs.datastore.preferences)
    implementation(libs.coroutines.android)
    // The generated sound bindings load their library through JNA (same artifact as core-bindings).
    if (withSound) debugImplementation("${libs.jna.get()}@aar")

    testImplementation(project(":test-fixtures"))
    testImplementation(libs.junit)
    testImplementation(libs.okhttp.mockwebserver)
    testImplementation(libs.okhttp.tls)
    testImplementation(libs.robolectric)
    testImplementation(libs.androidx.test.core)
    testImplementation(libs.jna)
    testImplementation(libs.json)
    testImplementation(libs.coroutines.test)
}

// PIT (https://pitest.org/quickstart/gradle/): `just mutants` passes the changed classes as
// -Pgs.mutants.classes=a.b.C*,d.e.F*. Without it only the report format is set and nothing else is
// computed, so normal builds read no test sources at configuration time.
// Only plain JUnit tests run: the Robolectric tests (found by their source) are excluded,
// since they need the Android runtime and would make PIT's many test runs slow.
// The XML report (build/reports/pitest/debug/mutations.xml) is read by scripts/lib/pit-report.mjs.
pitest {
    outputFormats.set(setOf("XML"))
    timestampedReports.set(false)
    val changed = providers.gradleProperty("gs.mutants.classes").orNull
    if (changed != null) {
        targetClasses.set(changed.split(",").map { it.trim() }.filter { it.isNotEmpty() }.toSet())
        val robolectricTests =
            fileTree("src/test") { include("**/*.kt") }
                .filter { it.readText().contains("Robolectric") }
                .map { f ->
                    f.path.substringAfter("src/test/kotlin/").removeSuffix(".kt").replace('/', '.')
                }
                .toSet()
        targetTests.set(setOf("org.guardedsleep.app.*"))
        excludedTestClasses.set(robolectricTests)
        threads.set(2)
        jvmArgs.set(listOf("-Djna.library.path=${coreHostLibDir()}"))
    }
}
