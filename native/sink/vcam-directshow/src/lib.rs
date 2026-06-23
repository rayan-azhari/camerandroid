//! Windows DirectShow virtual-camera sink (Softcam-backed). Broadest app compatibility — Zoom,
//! Discord, OBS, browsers. v1. Skeleton: Phase 1.
#![cfg(windows)]

use frame_bus::Frame;
use sink::{SinkError, SinkFormat, VirtualCameraSink};

/// Publishes frames into Softcam's shared-memory buffer; its DirectShow filter (loaded into the
/// consuming app) reads them.
pub struct DirectShowSink {
    name: String,
}

impl DirectShowSink {
    pub fn new() -> Result<Self, SinkError> {
        Ok(Self { name: "Antigravity Cam".into() })
    }
}

impl VirtualCameraSink for DirectShowSink {
    fn name(&self) -> &str {
        &self.name
    }

    fn start(&mut self, _format: SinkFormat) -> Result<(), SinkError> {
        // TODO(phase-1): open/create the Softcam shared buffer for the negotiated format.
        Err(SinkError::Unavailable("DirectShow/Softcam sink not yet implemented".into()))
    }

    fn submit(&mut self, _frame: &Frame) -> Result<(), SinkError> {
        unimplemented!("write frame into Softcam shared buffer — Phase 1")
    }

    fn stop(&mut self) -> Result<(), SinkError> {
        Ok(())
    }
}
