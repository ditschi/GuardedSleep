package org.guardedsleep.app.media

/**
 * The track volume factor for an alert gain in percent: limited to 0..200 %, so 250 % plays at 2.0
 * and -10 % at 0.0. A pure function outside `media/libwebrtc` so the JVM tests can pin the mapping
 * without the native libwebrtc.
 */
fun playbackGainFactor(pct: Int): Double = pct.coerceIn(0, 200) / 100.0
