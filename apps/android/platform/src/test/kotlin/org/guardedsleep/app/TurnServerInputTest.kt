package org.guardedsleep.app

import org.guardedsleep.app.pairing.TurnServerInput
import org.guardedsleep.app.pairing.TurnServerInput.Result
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** The address and credential rules of the TURN server the user types. */
class TurnServerInputTest {
    private fun address(url: String) = TurnServerInput.validate(url, "", "")

    @Test
    fun validAddresses() {
        listOf(
                "turn:203.0.113.10:3478",
                "turns:turn.example.org:5349?transport=tcp",
                "turn:[2001:db8::1]:3478",
                "turn:host",
                "  turn:host:65535?transport=udp  ",
            )
            .forEach { assertTrue(it, address(it) is Result.Ok) }
    }

    @Test
    fun invalidAddresses() {
        listOf(
                "stun:x",
                "turn:",
                "turn: host",
                "turn:host:0",
                "turn:host:70000",
                "turn:host?transport=sctp",
                "https://x",
                "turn:-host",
                "turn:.host",
                "",
            )
            .forEach { assertEquals(it, Result.InvalidAddress, address(it)) }
    }

    @Test
    fun addressAndUserNameAreTrimmedPasswordIsNot() {
        val r = TurnServerInput.validate(" turn:h ", " u ", " pw ")
        assertEquals(Result.Ok("turn:h", "u", " pw "), r)
    }

    @Test
    fun credentialRules() {
        val url = "turn:h"
        assertEquals(Result.InvalidCredentials, TurnServerInput.validate(url, "u", ""))
        assertEquals(Result.InvalidCredentials, TurnServerInput.validate(url, "", "pw"))
        val long = "a".repeat(257)
        assertEquals(Result.InvalidCredentials, TurnServerInput.validate(url, long, "pw"))
        assertEquals(Result.InvalidCredentials, TurnServerInput.validate(url, "u", long))
        val max = "a".repeat(256)
        assertTrue(TurnServerInput.validate(url, max, max) is Result.Ok)
        assertTrue(TurnServerInput.validate(url, "", "") is Result.Ok)
    }
}
