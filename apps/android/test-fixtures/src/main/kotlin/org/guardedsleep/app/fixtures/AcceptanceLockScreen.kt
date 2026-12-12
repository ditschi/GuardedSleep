package org.guardedsleep.app.fixtures

/**
 * Acceptance verbs of the `lock-screen-status` capability (the monitor over the system lock
 * screen). `unlocks` is shared with `parent-alerts` (`AcceptanceParentAlerts.kt`). Adding a verb
 * for this capability touches this file and `openspec/glossary/lock-screen-status.md` only.
 */
interface LockScreenVerbs : DeviceContext {
    /** The system keyguard is up on this phone; what needs an unlock waits for [unlocks]. */
    fun locksThePhone() {
        locked = true
        driver.keyguardLocked(role, true)
    }

    /** The monitoring screen is (or, with false, is no longer) shown over the keyguard. */
    fun showsMonitorOverKeyguard(shown: Boolean = true) = driver.monitorOverKeyguard(role, shown)

    /** The system unlock request is cancelled: the phone stays locked and nothing runs. */
    fun cancelsTheUnlock() {
        pendingUnlock = null
    }
}
