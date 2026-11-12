package org.guardedsleep.app.link

/**
 * The talk playback key of an attempt: mailbox ids and attempt handles are local to one link, so
 * the key carries the lane in its upper 32 bits and the core's `u32` attempt handle in the lower
 * ones (a plain link is lane 0). A `Long`, so no handle can be truncated.
 */
internal object AttemptKey {
    private const val BITS = 32
    private const val MASK = 0xFFFF_FFFFL

    fun of(lane: Int, attempt: UInt): Long = (lane.toLong() shl BITS) or attempt.toLong()

    fun lane(key: Long): Int = (key shr BITS).toInt()

    fun attempt(key: Long): UInt = (key and MASK).toUInt()
}
