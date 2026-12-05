package org.guardedsleep.app.devsound

import org.json.JSONArray
import org.json.JSONObject

/** The device facts an entry may carry; never an id, a name or anything about the network. */
data class DeviceInfo(val model: String, val androidVersion: String, val appVersion: String)

/**
 * One segment (at most 30 s) of a loud period. Exactly the fields the spec allows: no pairing or
 * room id, no device or peer name, no address, no location. "Noise event sent" comes from the core
 * notice, per segment (D48).
 */
data class ReportEntry(
    val startMs: Long,
    val durationMs: Long,
    val peakLevel: Double,
    val noiseThreshold: Double,
    val holdMs: Long,
    val noiseEventSent: Boolean,
    val segmentIndex: Int,
    val modelId: String,
    val modelVersion: String,
    val result: SoundResult,
    val device: DeviceInfo,
) {
    fun toJson(): JSONObject =
        JSONObject()
            .put("startMs", startMs)
            .put("durationMs", durationMs)
            .put("peakLevel", peakLevel)
            .put("noiseThreshold", noiseThreshold)
            .put("holdMs", holdMs)
            .put("noiseEventSent", noiseEventSent)
            .put("segmentIndex", segmentIndex)
            .put("modelId", modelId)
            .put("modelVersion", modelVersion)
            .put(
                "topClasses",
                JSONArray(
                    result.topClasses.map {
                        JSONObject().put("name", it.name).put("score", it.score)
                    }
                ),
            )
            .put("groupScores", JSONObject(result.groupScores))
            .also { o -> result.headGroupScores?.let { o.put("headGroupScores", JSONObject(it)) } }
            .put("inferenceMs", result.inferenceMs)
            .put("memoryKb", result.memoryKb)
            .put("deviceModel", device.model)
            .put("androidVersion", device.androidVersion)
            .put("appVersion", device.appVersion)
}
