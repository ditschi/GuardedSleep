package org.guardedsleep.app.devsound

import java.nio.ByteBuffer
import java.nio.ByteOrder

/** The snippet format: mono 16-bit PCM at 32 kHz in a plain WAV container. */
internal object Wav {
    const val RATE = 32_000
    const val HEADER_BYTES = 44

    fun encode(pcm: ShortArray, len: Int): ByteArray {
        val data = len * 2
        val b = ByteBuffer.allocate(HEADER_BYTES + data).order(ByteOrder.LITTLE_ENDIAN)
        b.put("RIFF".toByteArray()).putInt(36 + data).put("WAVE".toByteArray())
        b.put("fmt ".toByteArray()).putInt(16).putShort(1).putShort(1)
        b.putInt(RATE).putInt(RATE * 2).putShort(2).putShort(16)
        b.put("data".toByteArray()).putInt(data)
        for (i in 0 until len) b.putShort(pcm[i])
        return b.array()
    }

    /** The playing time of a WAV of [bytes] bytes. */
    fun lengthMs(bytes: Long): Long = maxOf(0L, bytes - HEADER_BYTES) * 1000 / (RATE * 2)

    /** The samples of a WAV [encode] wrote (mono 16-bit little endian after the header). */
    fun decode(wav: ByteArray): ShortArray {
        val n = maxOf(0, wav.size - HEADER_BYTES) / 2
        val b = ByteBuffer.wrap(wav, HEADER_BYTES, n * 2).order(ByteOrder.LITTLE_ENDIAN)
        return ShortArray(n) { b.short }
    }
}
