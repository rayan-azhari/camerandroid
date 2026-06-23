//! Linux virtual-camera sink: writes decoded frames to a `v4l2loopback` `/dev/videoN` node, which
//! every V4L2 app reads as a normal webcam. Simpler than Windows — the kernel module is the IPC, so
//! there is no DLL injection or per-consumer shared memory. LATER PHASE (L1).
//!
//! Prerequisite (user-installed, not bundled): `akmod-v4l2loopback` from RPM Fusion, with its MOK
//! key enrolled so the module loads under Secure Boot. See implementation_plan.md §8.
#![cfg(target_os = "linux")]

use frame_bus::Frame;
use sink::{SinkError, SinkFormat, VirtualCameraSink};

pub struct V4l2LoopbackSink {
    name: String,
    device: String,
}

impl V4l2LoopbackSink {
    /// `device` is the loopback node, e.g. `/dev/video10`.
    pub fn new(device: impl Into<String>) -> Result<Self, SinkError> {
        Ok(Self { name: "Antigravity Cam".into(), device: device.into() })
    }
}

impl VirtualCameraSink for V4l2LoopbackSink {
    fn name(&self) -> &str {
        &self.name
    }

    fn start(&mut self, _format: SinkFormat) -> Result<(), SinkError> {
        // TODO(phase-L1): open self.device, VIDIOC_S_FMT to the negotiated format.
        Err(SinkError::Unavailable(format!(
            "v4l2loopback sink not yet implemented (target {})",
            self.device
        )))
    }

    fn submit(&mut self, _frame: &Frame) -> Result<(), SinkError> {
        unimplemented!("write frame bytes to the v4l2loopback fd — Phase L1")
    }

    fn stop(&mut self) -> Result<(), SinkError> {
        Ok(())
    }
}
