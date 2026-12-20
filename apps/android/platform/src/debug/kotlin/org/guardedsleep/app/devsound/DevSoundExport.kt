package org.guardedsleep.app.devsound

import java.io.File
import org.guardedsleep.app.link.Clock

/**
 * The developer's export: decrypted snippets and one `report.jsonl` in the app's external files
 * folder, for `adb pull`. It is the only path the data leaves the store, and the folder is deleted
 * after [EXPIRY_MS] (the caller keeps the export time).
 */
class DevSoundExport(val dir: File, private val store: DevSoundStore, private val clock: Clock) {
    /** Replaces the folder with the current store content; returns the export time. */
    fun export(): Long {
        dir.deleteRecursively()
        dir.mkdirs()
        val lines = StringBuilder()
        for (item in store.readAll()) {
            val entry = item.entry
            if (item.wav != null) {
                val name = item.base + ".wav"
                File(dir, name).writeBytes(item.wav)
                entry.put("snippetFile", name)
            }
            lines.append(entry.toString()).append('\n')
        }
        File(dir, "report.jsonl").writeText(lines.toString())
        File(dir, "README.txt").writeText(README)
        return clock.wallMs()
    }

    fun exists(): Boolean = dir.exists()

    fun delete() {
        dir.deleteRecursively()
    }

    /** True when the folder was removed because it is older than [EXPIRY_MS] or has no stamp. */
    fun expireIfDue(exportedAtMs: Long?): Boolean {
        if (!dir.exists()) return false
        val due = exportedAtMs == null || clock.wallMs() - exportedAtMs >= EXPIRY_MS
        if (due) delete()
        return due
    }

    companion object {
        const val EXPIRY_MS = 24L * 3_600_000
        private const val README =
            "GuardedSleep developer sound export. Each report.jsonl line is one segment (at most 30 s) " +
                "of a loud period; segmentIndex counts them from 0. Its WAV (mono 16-bit, 32 kHz) " +
                "is named in snippetFile. noiseEventSent is true when the core's notice that a " +
                "noise event was sent fell inside the segment's window; it is evaluated per " +
                "segment, and a lost connection may make it differ from what the parent device " +
                "received. " +
                "A review label in an entry is a person's guess from listening, not ground truth.\n"
    }
}
