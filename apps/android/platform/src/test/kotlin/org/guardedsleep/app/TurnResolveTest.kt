package org.guardedsleep.app

import org.guardedsleep.app.pairing.TurnCredentials
import org.guardedsleep.app.pairing.TurnServerInput
import org.guardedsleep.app.pairing.TurnServerInput.Result
import org.junit.Assert.assertEquals
import org.junit.Test

/** How a typed entry resolves against the saved TURN credentials. */
class TurnResolveTest {
    private val saved = TurnCredentials("turn:h", "u", "pw")

    private fun savedEntry(r: TurnServerInput.Resolution) =
        (r as TurnServerInput.Resolution.Saved).turn

    @Test
    fun resolveKeepsTheSavedPasswordForAnUnchangedEntry() {
        assertEquals(saved, savedEntry(TurnServerInput.resolve(saved, "turn:h", "u", "")))
    }

    @Test
    fun resolveDoesNotKeepItWhenAddressOrUserNameChanged() {
        val invalid = TurnServerInput.Resolution.Invalid(Result.InvalidCredentials)
        assertEquals(invalid, TurnServerInput.resolve(saved, "turn:other", "u", ""))
        assertEquals(invalid, TurnServerInput.resolve(saved, "turn:h", "v", ""))
    }

    @Test
    fun resolveTrimsAddressAndUserNameButNotThePassword() {
        assertEquals(
            TurnCredentials("turn:h", "u", " pw "),
            savedEntry(TurnServerInput.resolve(null, " turn:h ", " u ", " pw ")),
        )
    }

    @Test
    fun resolveClearsOnAnEmptyAddress() {
        assertEquals(
            TurnServerInput.Resolution.Cleared,
            TurnServerInput.resolve(saved, " ", "", ""),
        )
    }

    @Test
    fun resolveReportsAnInvalidAddress() {
        assertEquals(
            TurnServerInput.Resolution.Invalid(Result.InvalidAddress),
            TurnServerInput.resolve(saved, "stun:x", "u", "pw"),
        )
    }
}
