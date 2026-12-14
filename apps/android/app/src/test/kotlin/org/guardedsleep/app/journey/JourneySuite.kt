package org.guardedsleep.app.journey

import org.junit.runner.RunWith
import org.junit.runners.Suite

/**
 * All journey classes, then the writer check, in this order. Gradle runs this suite only (the
 * journey classes are excluded from its own scan in `app/build.gradle.kts`), so the check always
 * sees every journey's writes. Running one journey class from the IDE or with `--tests` still works
 * without the check.
 */
@RunWith(Suite::class)
@Suite.SuiteClasses(
    UiJourneyTest::class,
    AlertSettingJourneyTest::class,
    PauseJourneyTest::class,
    OutputRouteJourneyTest::class,
    ConnectionRowJourneyTest::class,
    ConnectionRowNarrowJourneyTest::class,
    ConnectionInUseJourneyTest::class,
    ForgetConfirmationJourneyTest::class,
    FullRoleJourneyTest::class,
    NameStepJourneyTest::class,
    RoleChoiceJourneyTest::class,
    GearJourneyTest::class,
    PlacesFullJourneyTest::class,
    ParentGateJourneyTest::class,
    WriterCheckTest::class,
)
class JourneySuite {
    companion object {
        /** The single list: the suite annotation minus the writer check. */
        val journeyClasses: List<Class<*>> =
            JourneySuite::class
                .java
                .getAnnotation(Suite.SuiteClasses::class.java)
                .value
                .map { it.java }
                .filter { it != WriterCheckTest::class.java }
    }
}
