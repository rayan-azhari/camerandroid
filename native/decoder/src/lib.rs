//! Decoder — compressed video from the phone -> raw [`Frame`]s for the [`frame_bus`](frame_bus).
//!
//! Standardised on ffmpeg/libav so the same code path serves Windows and Linux, with hardware
//! acceleration selected per platform (D3D11VA/MF on Windows, VA-API on Fedora; NVDEC where the
//! proprietary driver is present). MJPEG can be passed through undecoded for the Phase 0 USB path.
//!
//! Status: skeleton (Phase 0). The `Decoder` trait is the seam; the ffmpeg implementation lands
//! alongside the Phase 0 USB pipe and is extended for H.264 in Phase 3.

use frame_bus::Frame;

/// Wire codec carried by the transport.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Codec {
    /// Phase 0 USB path — often passed straight through to the sink.
    Mjpeg,
    /// Phase 3 Wi-Fi path — hardware-encoded on the phone via MediaCodec.
    H264,
}

/// Optional hardware-acceleration backend. `Auto` probes per platform; `None` forces software.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum HwAccel {
    #[default]
    Auto,
    None,
}

#[derive(Debug, thiserror::Error)]
pub enum DecodeError {
    #[error("unsupported codec: {0:?}")]
    UnsupportedCodec(Codec),
    #[error("decoder backend error: {0}")]
    Backend(#[from] anyhow::Error),
}

/// Decodes a stream of compressed packets into raw frames. One instance per active stream.
pub trait Decoder: Send {
    /// Feed one compressed access unit; returns the decoded frame(s) it produced (may be empty
    /// while the decoder buffers, may be >1 on flush).
    fn decode(&mut self, packet: &[u8]) -> Result<Vec<Frame>, DecodeError>;

    /// Drain any buffered frames at end-of-stream.
    fn flush(&mut self) -> Result<Vec<Frame>, DecodeError>;
}

/// Construct a decoder for `codec`. (Phase 0: `unimplemented!` until the ffmpeg backend lands.)
pub fn new_decoder(codec: Codec, _hw: HwAccel) -> Result<Box<dyn Decoder>, DecodeError> {
    let _ = codec;
    unimplemented!("ffmpeg-backed decoder — Phase 0 (MJPEG) / Phase 3 (H.264)")
}
