//! Windows Media Foundation virtual-camera sink via `MFCreateVirtualCamera` (Win11 22H2+).
//! Shows up in Windows Camera / Teams / Frame-Server apps. Shipped alongside DirectShow so the
//! feed appears in the widest set of apps. v1, Phase 4. Reference: smourier/VCamSample (MIT).
#![cfg(windows)]

use frame_bus::Frame;
use sink::{SinkError, SinkFormat, VirtualCameraSink};

pub struct MediaFoundationSink {
    name: String,
}

impl MediaFoundationSink {
    pub fn new() -> Result<Self, SinkError> {
        Ok(Self { name: "Antigravity Cam".into() })
    }
}

impl VirtualCameraSink for MediaFoundationSink {
    fn name(&self) -> &str {
        &self.name
    }

    fn start(&mut self, _format: SinkFormat) -> Result<(), SinkError> {
        // TODO(phase-4): register the MF virtual camera + its media source reading the frame bus.
        Err(SinkError::Unavailable("MediaFoundation sink not yet implemented".into()))
    }

    fn submit(&mut self, _frame: &Frame) -> Result<(), SinkError> {
        unimplemented!("hand frame to the MF media source — Phase 4")
    }

    fn stop(&mut self) -> Result<(), SinkError> {
        Ok(())
    }
}
