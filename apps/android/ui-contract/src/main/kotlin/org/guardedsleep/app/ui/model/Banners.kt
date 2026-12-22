package org.guardedsleep.app.ui.model

/*
 * Which notices the parent monitor shows and in which order (`parent-alerts` "Banner priority on
 * the monitor"). Presentation only: every fact comes from the contract models and nothing here
 * decides about the link, an alert or a timer. The web client mirrors this file in
 * `apps/web/src/lib/ui/banners.ts`; a contract mirror test compares the order.
 */

/** At most this many banners show; the rest fold into one "+N more" row. */
const val BANNER_LIMIT = 2

/**
 * The kinds of banner, in the order they rank: the declaration order is the priority (security
 * first, "Paused" last). The web client adds three browser kinds right below [READINESS].
 */
enum class BannerKind {
    SECURITY,
    MIC_SILENT,
    READINESS,
    BABY_BATTERY_LOW,
    SILENCE,
    UNIT_WARNING,
    WEAK_CONNECTION,
    PAUSED,
    GENTLE_ALERTS,
}

/** How loud a banner is; each new banner of [WARN] or higher is announced once. */
enum class BannerLevel {
    NOTE,
    INFO,
    WARN,
    ALERT,
}

/** One banner; [id] tells apart banners of one kind (the readiness item, the unit warning). */
data class Banner(val kind: BannerKind, val id: String = kind.name.lowercase())

/** The banners that show and the ones folded into "+N more", each in rank order. */
data class BannerStack(val shown: List<Banner>, val folded: List<Banner>)

fun bannerLevel(kind: BannerKind): BannerLevel =
    when (kind) {
        BannerKind.SECURITY -> BannerLevel.ALERT
        BannerKind.MIC_SILENT,
        BannerKind.READINESS,
        BannerKind.BABY_BATTERY_LOW,
        BannerKind.SILENCE,
        BannerKind.UNIT_WARNING,
        BannerKind.WEAK_CONNECTION -> BannerLevel.WARN
        BannerKind.PAUSED,
        BannerKind.GENTLE_ALERTS -> BannerLevel.INFO
    }

/**
 * Stable by rank: banners of one kind keep the order they were given in. Quiet says what this
 * device does now, so it never folds and takes no place of a warning: it comes on top of [limit],
 * at its own rank (`parent-alerts` "Quiet stays visible").
 */
fun rankBanners(banners: List<Banner>, limit: Int = BANNER_LIMIT): BannerStack {
    val ranked = banners.sortedBy { it.kind.ordinal }
    val (quiet, rest) = ranked.partition { it.kind == BannerKind.PAUSED }
    return BannerStack((rest.take(limit) + quiet).sortedBy { it.kind.ordinal }, rest.drop(limit))
}

/** The unit warnings that become banners of their own kind (the rest have their own place). */
private val UNIT_WARNING_BANNERS = listOf("page_hidden", "wake_lock_off", "resumed_from_sleep")

/**
 * Every notice the monitor has right now, in no particular order; [rankBanners] orders them. The
 * readiness banner is the worst failing item (the checker lists them worst first). Facts that the
 * baby device last reported (battery, silence, warnings) count only while connected, so a banner
 * never states something the parent can no longer verify.
 */
fun parentBanners(p: ParentMonitorState, wallNowMs: Long): List<Banner> {
    val connected = p.link.phase == LinkPhase.CONNECTED
    return listOfNotNull(Banner(BannerKind.SECURITY).takeIf { p.securityWarning }) +
        micBanners(p.peer, connected) +
        listOfNotNull(
            p.readiness.firstOrNull()?.let { Banner(BannerKind.READINESS, it.name.lowercase()) }
        ) +
        listOfNotNull(
            Banner(BannerKind.BABY_BATTERY_LOW).takeIf { connected && batteryLow(p.peer) }
        ) +
        listOfNotNull(
            Banner(BannerKind.SILENCE).takeIf { connected && silenceMayDisturb(p.peer) }
        ) +
        unitWarningBanners(p.peer, connected) +
        listOfNotNull(
            Banner(BannerKind.WEAK_CONNECTION).takeIf {
                connected && p.link.quality == LinkQuality.POOR
            }
        ) +
        listOfNotNull(Banner(BannerKind.PAUSED).takeIf { p.pausedAt(wallNowMs) }) +
        listOfNotNull(
            Banner(BannerKind.GENTLE_ALERTS).takeIf {
                (p.softWindowUntilWallMs ?: Long.MIN_VALUE) > wallNowMs
            }
        )
}

private fun micBanners(peer: PeerStatusUi, connected: Boolean): List<Banner> {
    if (!connected) return emptyList()
    return listOfNotNull(
        Banner(BannerKind.MIC_SILENT, "mic_silent").takeIf { peer.micSilent == true },
        Banner(BannerKind.MIC_SILENT, "mic_permission_lost").takeIf {
            "mic_permission_lost" in peer.unitWarnings
        },
    )
}

private fun batteryLow(peer: PeerStatusUi): Boolean {
    val pct = peer.batteryPct ?: return false
    if (peer.charging == true) return false
    return pct >= BabyBattery.CRITICAL_PCT && pct < BabyBattery.LOW_PCT
}

/** The baby phone (not a browser) may still light, buzz or ring. */
private fun silenceMayDisturb(peer: PeerStatusUi): Boolean {
    if (peer.isWebClient) return false
    return when (peer.silence) {
        SilenceStatus.SCREEN_MAY_LIGHT,
        SilenceStatus.MAY_BUZZ,
        SilenceStatus.MAY_RING,
        SilenceStatus.NO_ACCESS -> true
        SilenceStatus.SILENT,
        SilenceStatus.UNKNOWN -> false
    }
}

private fun unitWarningBanners(peer: PeerStatusUi, connected: Boolean): List<Banner> {
    if (!connected) return emptyList()
    return peer.unitWarnings
        .filter { it in UNIT_WARNING_BANNERS }
        .map { Banner(BannerKind.UNIT_WARNING, "unit_warning_$it") }
}
