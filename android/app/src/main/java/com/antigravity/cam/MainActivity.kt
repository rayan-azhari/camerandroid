package com.antigravity.cam

import android.app.Activity
import android.os.Bundle

/**
 * Entry point. Requests the CAMERA permission, starts [com.antigravity.cam.service.CaptureService],
 * and shows the on-device preview + connection status.
 *
 * Status: stub (Phase 0). UI and permission flow land alongside the first capture pipeline.
 */
class MainActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        // TODO(phase-0): request CAMERA permission, bind CaptureService, render preview + status.
    }
}
