package com.antigravity.cam.service

import android.app.Service
import android.content.Intent
import android.os.IBinder

/**
 * Foreground service (type=camera) that keeps Camera2 capture, encoding, streaming, and the control
 * server alive while the app is backgrounded. Android 14+ requires the typed FGS + the
 * FOREGROUND_SERVICE_CAMERA permission (declared in the manifest).
 *
 * Status: stub (Phase 0/2). Owns Camera2Controller + VideoStreamer + ControlServer.
 */
class CaptureService : Service() {

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        // TODO(phase-0): startForeground(notification, FOREGROUND_SERVICE_TYPE_CAMERA);
        //                start capture + streamer + control server.
        return START_STICKY
    }

    override fun onBind(intent: Intent?): IBinder? = null
}
