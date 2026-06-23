package com.antigravity.cam.camera

/**
 * Owns the Camera2 capture session and all manual sensor controls.
 *
 * Manual controls require INFO_SUPPORTED_HARDWARE_LEVEL == FULL, or LIMITED + the MANUAL_SENSOR /
 * MANUAL_POST_PROCESSING capabilities. [queryCapabilities] reports what the device actually supports
 * (and the valid ranges) so the desktop UI can gate/grey-out controls — never assume a control
 * exists. See implementation_plan.md §6.
 *
 * Status: stub (Phase 2). Adapt manual-control code from SimpleRawCamera (MIT).
 */
class Camera2Controller {

    /** Hardware-reported support + valid ranges, sent to the desktop to bound the sliders. */
    data class Capabilities(
        val manualSensor: Boolean,
        val manualWhiteBalance: Boolean,
        val isoRange: IntRange?,             // SENSOR_INFO_SENSITIVITY_RANGE
        val exposureTimeNanosRange: LongRange?, // SENSOR_INFO_EXPOSURE_TIME_RANGE
        val minFocusDistance: Float?,        // LENS_INFO_MINIMUM_FOCUS_DISTANCE
        val supportedSizes: List<Pair<Int, Int>>,
    )

    fun queryCapabilities(): Capabilities =
        TODO("read CameraCharacteristics for the selected camera — Phase 2")

    // Each setter switches the relevant auto mode OFF, then applies the manual value via a repeating
    // CaptureRequest. Implemented in Phase 2.
    fun setIso(iso: Int): Unit = TODO("CONTROL_AE_MODE=OFF; SENSOR_SENSITIVITY")
    fun setExposureTimeNanos(nanos: Long): Unit = TODO("CONTROL_AE_MODE=OFF; SENSOR_EXPOSURE_TIME")
    fun setWhiteBalanceGains(r: Float, g: Float, b: Float): Unit =
        TODO("CONTROL_AWB_MODE=OFF; COLOR_CORRECTION_GAINS")
    fun setFocusDistance(diopters: Float): Unit = TODO("CONTROL_AF_MODE=OFF; LENS_FOCUS_DISTANCE")
}
