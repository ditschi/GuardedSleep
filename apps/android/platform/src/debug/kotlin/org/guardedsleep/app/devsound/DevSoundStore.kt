package org.guardedsleep.app.devsound

import android.security.keystore.KeyPermanentlyInvalidatedException
import java.io.File
import javax.crypto.AEADBadTagException
import org.guardedsleep.app.link.Clock
import org.guardedsleep.app.pairing.PairingCipher
import org.guardedsleep.app.ui.model.ReviewLabel
import org.json.JSONObject

data class StoreCounts(val entries: Int, val snippets: Int)

/**
 * One stored report entry with its decrypted snippet WAV, when audio was kept. [snippetMs] is the
 * snippet's playing time (0 without one), read from the file size, so listing decrypts no audio.
 */
class StoredItem(
    val base: String,
    val entry: JSONObject,
    val wav: ByteArray?,
    val snippetMs: Long = 0L,
)

/**
 * The encrypted local store of report entries (`.rep`, JSON) and snippets (`.snd`, WAV). Files are
 * named `<storedAtMs>-<seq>` so retention and the size cap need no decryption. Everything is sealed
 * with [cipher]; the key is never next to the data. Sweeps are best effort and run from the
 * caller's thread: no WorkManager, no temp files.
 */
class DevSoundStore(
    private val dir: File,
    private val cipher: PairingCipher,
    private val clock: Clock,
    private val capBytes: Long = CAP_BYTES,
) {
    private var seq = 0

    @Synchronized
    fun write(entry: JSONObject, wav: ByteArray?) {
        dir.mkdirs()
        val base = nextBase()
        if (wav != null) {
            File(dir, "$base$SND").writeBytes(cipher.encrypt(wav))
            entry.put("snippetFile", "$base$SND")
        }
        File(dir, "$base$REP").writeBytes(cipher.encrypt(entry.toString().toByteArray()))
        enforceCap()
    }

    @Synchronized
    fun counts(): StoreCounts {
        val names = dir.list().orEmpty()
        return StoreCounts(names.count { it.endsWith(REP) }, names.count { it.endsWith(SND) })
    }

    @Synchronized fun sizeBytes(): Long = dir.listFiles().orEmpty().sumOf { it.length() }

    @Synchronized
    fun readAll(): List<StoredItem> =
        bases().mapNotNull { base ->
            try {
                val json = JSONObject(String(cipher.decrypt(File(dir, "$base$REP").readBytes())))
                val snd = File(dir, "$base$SND")
                StoredItem(base, json, if (snd.exists()) cipher.decrypt(snd.readBytes()) else null)
            } catch (_: Exception) {
                null
            }
        }

    /** Every stored entry, oldest first, without decrypting any snippet (the review's list). */
    @Synchronized
    fun entries(): List<StoredItem> =
        bases().mapNotNull { base ->
            try {
                val json = JSONObject(String(cipher.decrypt(File(dir, "$base$REP").readBytes())))
                // The seal adds a few bytes, which is under 1 ms of audio.
                StoredItem(base, json, null, Wav.lengthMs(File(dir, "$base$SND").length()))
            } catch (_: Exception) {
                null
            }
        }

    /** The decrypted snippet WAV of [base], or null (gone, unreadable). Held in memory only. */
    @Synchronized
    fun wav(base: String): ByteArray? =
        try {
            cipher.decrypt(File(dir, "$base$SND").readBytes())
        } catch (_: Exception) {
            null
        }

    /**
     * Stores [label] in the entry [base] and keeps its name and so its retention date. The new
     * sealed entry goes to a tmp file and is renamed over the old one; a stop in between leaves the
     * old entry whole and a tmp file the next sweep deletes.
     */
    @Synchronized
    fun setLabel(base: String, label: ReviewLabel): Boolean =
        try {
            val rep = File(dir, "$base$REP")
            val json = JSONObject(String(cipher.decrypt(rep.readBytes())))
            json.put("label", labelName(label)).put("labelledAtMs", clock.wallMs())
            val tmp = File(dir, "$base$REP$TMP")
            tmp.writeBytes(cipher.encrypt(json.toString().toByteArray()))
            tmp.renameTo(rep).also { if (!it) tmp.delete() }
        } catch (_: Exception) {
            false
        }

    /** Retention, future dates, an unreadable key and the size cap, in that order. */
    @Synchronized
    fun sweep() {
        val now = clock.wallMs()
        dir.listFiles().orEmpty().filter { it.name.endsWith(TMP) }.forEach { it.delete() }
        for (base in bases()) {
            val at = storedAt(base)
            if (now - at >= RETENTION_MS || at - now > FUTURE_MS) delete(base)
        }
        dropUnreadable()
        enforceCap()
    }

    @Synchronized
    fun deleteAll() {
        dir.listFiles().orEmpty().forEach { it.delete() }
    }

    /**
     * A file that fails its tag was sealed with a key that is gone (or is torn): deleted for good,
     * which for a lost key is the whole store. Any other failure (Keystore busy) keeps the file.
     */
    private fun dropUnreadable() {
        for (base in bases()) {
            val rep = File(dir, "$base$REP")
            if (!rep.exists()) {
                // A snippet whose entry never got written (killed in between).
                delete(base)
                continue
            }
            try {
                cipher.decrypt(rep.readBytes())
            } catch (e: Exception) {
                if (e.isUnrecoverable()) delete(base)
            }
        }
    }

    private fun enforceCap() {
        var total = sizeBytes()
        for (base in bases()) {
            if (total <= capBytes) return
            total -= delete(base)
        }
    }

    private fun delete(base: String): Long {
        var freed = 0L
        for (ext in listOf(REP, SND)) {
            val f = File(dir, "$base$ext")
            if (f.exists()) {
                freed += f.length()
                f.delete()
            }
        }
        return freed
    }

    /** Every stored base name, oldest first; a snippet without its entry counts as well. */
    private fun bases(): List<String> =
        dir.list()
            .orEmpty()
            .filter { it.endsWith(REP) || it.endsWith(SND) }
            .map { it.substringBeforeLast('.') }
            .distinct()
            .sorted()

    private fun storedAt(base: String): Long = base.substringBefore('-').toLongOrNull() ?: 0L

    private fun nextBase(): String {
        val at = clock.wallMs()
        while (true) {
            val base = "%015d-%04d".format(at, seq++)
            if (!File(dir, "$base$REP").exists()) return base
        }
    }

    companion object {
        /** 1 GB: the oldest data goes first beyond it. */
        const val CAP_BYTES = 1_000_000_000L
        const val RETENTION_MS = 30L * 24 * 3_600_000
        private const val FUTURE_MS = 24L * 3_600_000
        const val REP = ".rep"
        const val SND = ".snd"
        private const val TMP = ".tmp"
    }
}

private fun Exception.isUnrecoverable(): Boolean =
    this is AEADBadTagException ||
        this is KeyPermanentlyInvalidatedException ||
        this is IllegalArgumentException
