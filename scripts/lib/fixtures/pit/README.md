# PIT report fixtures

`mutations-survivor.xml` is a real PIT `mutations.xml`, trimmed to a few mutations (3 killed, the survivor
`removed call to ...TalkSpeaker::stopChime` at `TalkPlayout.close` line 103, plus a NO_COVERAGE entry if the run had one).
`mutations-clean.xml` keeps only the killed ones. Recorded on 2026-11-29 with the Gradle plugin
`pl.droidsonroids.pitest` 0.3.0 (latest on the Gradle Plugin Portal) and PIT 1.22.1 (its default) on the
`:platform` module (AGP 9.5.0, Gradle 9.8.2, Kotlin 2.4.21), through `scripts/gradle.sh :platform:pitestDebug`,
with `targetClasses` `org.guardedsleep.app.media.TalkPlayout*` and the JUnit test `TalkPlayoutTest` only.
The tests of `scripts/lib/pit-report.test.mjs` read these files; Gradle never runs in `just test`.
