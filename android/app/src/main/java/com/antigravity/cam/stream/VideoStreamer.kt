package com.antigravity.cam.stream

/**
 * Encodes camera frames (MediaCodec H.264, or MJPEG for the Phase 0 USB path) and streams them to
 * the desktop over Wi-Fi (RTSP/TCP) or USB (a TCP socket reached via `adb forward`).
 *
 * Status: stub. Phase 0 = MJPEG over USB; Phase 3 = hardware H.264 over Wi-Fi.
 * Adapt the encode + transport pipeline from VCamdroid / vancamera (both MIT).
 */
class VideoStreamer {

    enum class Codec { MJPEG, H264 }
    enum class Transport { USB_ADB, WIFI }

    fun start(codec: Codec, transport: Transport, port: Int): Unit =
        TODO("configure MediaCodec encoder + socket server — Phase 0/3")

    fun stop(): Unit = TODO()
}
