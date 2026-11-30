package org.guardedsleep.app.link

import java.util.concurrent.ExecutorService
import org.guardedsleep.app.pairing.TurnCredentials
import org.guardedsleep.app.pairing.TurnServerInput
import org.guardedsleep.app.pairing.TurnStore
import org.guardedsleep.app.ui.model.SettingsState
import org.guardedsleep.app.ui.model.TurnSaveResult
import org.guardedsleep.app.ui.model.TurnServerEntry

/** The user-entered TURN server: the sealed entry; the disk copy is written on [io]. */
internal class TurnSettings(private val store: TurnStore, private val io: ExecutorService) {
    @Volatile
    var credentials: TurnCredentials? = store.load()
        private set

    /** Resolves and applies an entry; the settings only change for SAVED and CLEARED. */
    @Synchronized
    fun save(entry: TurnServerEntry): TurnSaveResult =
        when (
            val r = TurnServerInput.resolve(credentials, entry.url, entry.username, entry.password)
        ) {
            TurnServerInput.Resolution.Cleared -> {
                clear()
                TurnSaveResult.CLEARED
            }
            is TurnServerInput.Resolution.Invalid -> invalid(r.reason)
            is TurnServerInput.Resolution.Saved -> {
                credentials = r.turn
                io.execute { runCatching { store.save(r.turn) } }
                TurnSaveResult.SAVED
            }
        }

    @Synchronized
    fun clear() {
        credentials = null
        io.execute { runCatching { store.clear() } }
    }

    private fun invalid(reason: TurnServerInput.Result) =
        if (reason == TurnServerInput.Result.InvalidAddress) {
            TurnSaveResult.INVALID_ADDRESS
        } else {
            TurnSaveResult.INVALID_CREDENTIALS
        }
}

internal fun withTurn(s: SettingsState, turn: TurnCredentials?): SettingsState =
    s.copy(
        turnUrl = turn?.url,
        turnUsername = turn?.username?.takeIf { it.isNotEmpty() },
        turnPasswordSaved = turn?.credential?.isNotEmpty() == true,
    )
