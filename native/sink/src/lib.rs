//! `VirtualCameraSink` — the one platform seam in the whole system.
//!
//! A sink takes decoded [`Frame`]s off the frame bus and publishes them as a system webcam that
//! other apps (Zoom, Teams, OBS, browsers) can select. Each OS needs its own implementation; the
//! rest of the pipeline (capture, transport, decode, control, UI) is platform-neutral.
//!
//! Implementations (separate crates so each can carry its own native FFI / build script):
//! - `vcam-directshow`      — Windows, Softcam (v1)
//! - `vcam-mediafoundation` — Windows, `MFCreateVirtualCamera` (v1)
//! - `vcam-v4l2loopback`    — Linux, `/dev/videoN` (later phase)

use frame_bus::{Frame, PixelFormat};

#[derive(Debug, thiserror::Error)]
pub enum SinkError {
    #[error("virtual camera backend unavailable: {0}")]
    Unavailable(String),
    #[error("requested format {0:?} not supported by this sink")]
    UnsupportedFormat(PixelFormat),
    #[error(transparent)]
    Backend(#[from] anyhow::Error),
}

/// The negotiated output format a sink will publish.
#[derive(Debug, Clone, Copy)]
pub struct SinkFormat {
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub format: PixelFormat,
}

/// A registered system virtual camera fed one frame at a time.
pub trait VirtualCameraSink: Send {
    /// Stable name shown in consuming apps' camera pickers.
    fn name(&self) -> &str;

    /// Register/start the virtual device and lock in the output format.
    fn start(&mut self, format: SinkFormat) -> Result<(), SinkError>;

    /// Publish one decoded frame. Caller guarantees `frame` matches the started format.
    fn submit(&mut self, frame: &Frame) -> Result<(), SinkError>;

    /// Unregister/stop the virtual device.
    fn stop(&mut self) -> Result<(), SinkError>;
}

/// Which backend to instantiate. The app picks based on platform + user preference (Windows v1
/// ships both Windows backends so the feed shows up in the widest set of apps).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SinkKind {
    DirectShow,
    MediaFoundation,
    V4l2Loopback,
}

/// Backends available on the current platform, in recommended order.
pub fn available_sinks() -> Vec<SinkKind> {
    if cfg!(windows) {
        vec![SinkKind::DirectShow, SinkKind::MediaFoundation]
    } else if cfg!(target_os = "linux") {
        vec![SinkKind::V4l2Loopback]
    } else {
        vec![]
    }
}
