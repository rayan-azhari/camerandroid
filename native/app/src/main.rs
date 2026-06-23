//! Antigravity Cam — native sidecar.
//!
//! Pipeline:  phone  ──transport──▶  receiver  ──▶  decoder  ──▶  frame bus  ──┬──▶  preview
//!                                                                             └──▶  virtual-camera sink
//!
//! The sidecar owns the real-time path and is driven by the Tauri desktop app over a local control
//! channel. It is intentionally headless so it can outlive/await the webview.
//!
//! Status: skeleton. Phase 0 fills in the USB/MJPEG receiver + a window preview; Phase 1 adds the
//! Softcam sink. See implementation_plan.md §5.

use anyhow::Result;
use sink::{available_sinks, SinkKind};

fn main() -> Result<()> {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    log::info!("Antigravity Cam sidecar v{}", env!("CARGO_PKG_VERSION"));
    log::info!("virtual-camera backends on this platform: {:?}", available_sinks());

    // TODO(phase-0): connect transport (adb-forward TCP / mDNS), build the decoder, spin the
    // frame bus, and render a preview window. Then (phase-1) attach a sink:
    match available_sinks().first() {
        Some(SinkKind::DirectShow) => log::info!("would start: DirectShow/Softcam sink (Windows)"),
        Some(SinkKind::MediaFoundation) => log::info!("would start: MediaFoundation sink (Windows)"),
        Some(SinkKind::V4l2Loopback) => log::info!("would start: v4l2loopback sink (Linux)"),
        Some(_) | None => log::warn!("no virtual-camera backend available on this platform yet"),
    }

    log::info!("skeleton only — no pipeline wired yet. See implementation_plan.md §5 (Phase 0).");
    Ok(())
}
