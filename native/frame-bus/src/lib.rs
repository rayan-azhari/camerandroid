//! Frame Bus — the decode-once / fan-out-many hand-off point.
//!
//! A single producer (the [`decoder`](../decoder/index.html)) writes decoded frames here; multiple
//! consumers (the preview and one or more virtual-camera sinks) read them. On Windows the readers
//! live in *other processes* (virtual-cam DLLs loaded into Zoom/Teams), so the backing store is a
//! shared-memory ring. On Linux the sink writes straight to the kernel device, so the bus is purely
//! in-process. Both are modelled behind [`FrameBus`].
//!
//! Status: skeleton (Phase 0). Types are defined; the shared-memory implementation lands in Phase 1.

use std::sync::Arc;

/// Raw pixel layout of a decoded [`Frame`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PixelFormat {
    /// Packed 4:2:2, the common V4L2 / virtual-cam interchange format.
    Yuyv422,
    /// Planar 4:2:0 (decoder-native for most H.264 streams).
    Nv12,
    /// 24-bit RGB, used by the preview path.
    Rgb24,
    /// Compressed MJPEG (Phase 0 USB path passes this through undecoded).
    Mjpeg,
}

/// One decoded video frame plus the metadata a sink needs to publish it.
#[derive(Debug, Clone)]
pub struct Frame {
    pub width: u32,
    pub height: u32,
    pub format: PixelFormat,
    /// Monotonic capture timestamp in microseconds (sourced from the phone).
    pub pts_micros: u64,
    /// Pixel data. `Arc` so fan-out to N consumers is a refcount bump, not a copy.
    pub data: Arc<[u8]>,
}

/// Errors surfaced by a [`FrameBus`] implementation.
#[derive(Debug, thiserror::Error)]
pub enum BusError {
    #[error("frame bus is closed")]
    Closed,
    #[error("backing store error: {0}")]
    Backing(#[from] anyhow::Error),
}

/// The producer/consumer hand-off. Implementations: an in-process broadcast channel (default) and
/// a cross-process shared-memory ring (`shmem` feature, Phase 1).
pub trait FrameBus: Send + Sync {
    /// Publish the latest frame, overwriting any frame not yet consumed (newest-wins; webcams care
    /// about latency, not completeness).
    fn publish(&self, frame: Frame) -> Result<(), BusError>;

    /// Subscribe a new consumer. Returns a reader yielding the most recent frame.
    fn subscribe(&self) -> Box<dyn FrameReader>;
}

/// A single consumer's view onto the bus.
pub trait FrameReader: Send {
    /// Block until a frame newer than the last one returned is available.
    fn next_frame(&mut self) -> Result<Frame, BusError>;
}

// TODO(phase-1): `ShmRing` — named file-mapping on Windows, `shm_open`/`memfd` on Linux, behind a
// `#[cfg]` split. For Phase 0 an in-process `tokio::sync::watch`-style broadcast is enough.
