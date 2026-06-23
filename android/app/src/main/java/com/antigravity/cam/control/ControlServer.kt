package com.antigravity.cam.control

/**
 * Bidirectional control channel (WebSocket) between the desktop UI and the phone.
 *
 * - Desktop -> phone: setIso / setExposure / setWhiteBalance / setFocus / setResolution commands.
 * - Phone -> desktop: the device's supported capabilities + valid ranges (so the UI can bound and
 *   grey-out controls), plus current state.
 *
 * Status: stub (Phase 2).
 */
class ControlServer {

    fun start(port: Int): Unit = TODO("start WebSocket server; route commands to Camera2Controller")

    fun stop(): Unit = TODO()
}
