package org.guardedsleep.app.link

import org.guardedsleep.app.ui.model.ParentDeviceStatus
import uniffi.guardedsleep_core.HubLinkState
import uniffi.guardedsleep_core.HubStatus

/**
 * What the baby unit's Parent devices list shows per saved parent (`baby-parent-devices-list`). The
 * hub decides the state (connected, places full, allowed, released, then the link's own); this only
 * renames it for the contract.
 */
internal fun parentDeviceStatusOf(state: HubLinkState): ParentDeviceStatus? = ROW_STATUS[state]

private val ROW_STATUS =
    mapOf(
        HubLinkState.CONNECTED to ParentDeviceStatus.CONNECTED,
        HubLinkState.PLACES_FULL to ParentDeviceStatus.PLACES_FULL,
        HubLinkState.ALLOWED to ParentDeviceStatus.ALLOWED,
        HubLinkState.RELEASED to ParentDeviceStatus.NOT_CONNECTED,
        HubLinkState.RECOVERING to ParentDeviceStatus.RECONNECTING,
        HubLinkState.WAITING to ParentDeviceStatus.WAITING,
        HubLinkState.PEER_STOPPED to ParentDeviceStatus.STOPPED_ON_PARENT,
        HubLinkState.NEEDS_PAIR_AGAIN to ParentDeviceStatus.NEEDS_PAIR_AGAIN,
        HubLinkState.FAILED to ParentDeviceStatus.FAILED,
    )

/** Hands each link's row status to the run that serves it (the hub's link id is the seat). */
internal fun applyRowStatuses(status: HubStatus, seatRuns: Map<Int, Run>) {
    status.links.forEach { seatRuns[it.link.toInt()]?.rowStatus = parentDeviceStatusOf(it.state) }
}
