// Split out of UiContract.kt (code-health Large File): the dev-build sound settings port.

package org.guardedsleep.app.ui.model

import kotlinx.coroutines.flow.StateFlow

/** What the developer sound section shows. */
data class DevSettingsState(
    val classify: Boolean = false,
    val keepAudio: Boolean = false,
    /** False when the build ships no sound engine: Classify stays off and a note is shown. */
    val engineAvailable: Boolean = false,
    val entryCount: Int = 0,
    val snippetCount: Int = 0,
    /** True while an export folder exists (it is deleted 24 h after the export). */
    val exported: Boolean = false,
    /** Dev builds: the baby screen never auto-locks. Off by default so the gate sees the lock. */
    val keepAwake: Boolean = false,
)

/** The developer sound switches and actions (dev builds only). */
interface DevSettings {
    val state: StateFlow<DevSettingsState>

    fun setClassify(on: Boolean)

    /** Ignored while Classify is off: audio is only kept together with the classifier. */
    fun setKeepAudio(on: Boolean)

    /** Dev builds: switches the baby screen's 30 s auto-lock off (testing aid, in memory only). */
    fun setKeepAwake(on: Boolean)

    /** Writes the decrypted snippets and report.jsonl to the app's external files folder. */
    fun export()

    /** Deletes every stored report entry, snippet and label. */
    fun deleteAll()

    /** The review screen (`sound-label-review`): stats, recordings, playback state. */
    val review: StateFlow<ReviewState>

    /** The review screen was opened or left; leaving stops playback. */
    fun reviewOpen()

    fun reviewClose()

    /** Plays one snippet; refused while monitoring runs. */
    fun play(base: String)

    fun stopPlayback()

    /** Rates one snippet; a second call replaces the first rating. */
    fun label(base: String, label: ReviewLabel)
}
