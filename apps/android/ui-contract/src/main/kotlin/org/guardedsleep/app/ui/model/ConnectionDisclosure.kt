package org.guardedsleep.app.ui.model

/**
 * How the live link runs, read by the platform from the selected ICE pair (`connection-status`
 * "Diagnostics show the connection path"): never decided in the UI.
 */
enum class ConnectionPath {
    /** Direct, both devices on the same local network. */
    LAN,
    /** Direct over the internet. */
    INTERNET,
    /** Relayed through a TURN server (encrypted end to end). */
    RELAYED,
}

/**
 * The operator of the project server, from `data/project-server.json` (generated list). Shown in
 * Settings, the project server section.
 */
data class ProjectServerUi(
    val operator: String,
    val country: String,
    val privacyPolicy: String,
    val imprint: String,
)
