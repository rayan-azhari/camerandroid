# CLAUDE.md — Antigravity Cam

Use an Android phone as a desktop webcam with **full manual hardware controls** (ISO, shutter,
white balance, focus, resolution, zoom), like Reincubate Camo. Windows 11 first, Fedora 44 (Linux)
later. MIT licensed.

**[implementation_plan.md](implementation_plan.md) is the source of truth** for architecture,
phasing, and the reasoning behind every decision. Read it before non-trivial work. This file is the
quick orientation + the rules that are easy to get wrong.

## Architecture in one breath

`phone (Camera2) → transport (Wi-Fi/USB) → native sidecar (receive → ffmpeg decode → Frame Bus) → VirtualCameraSink → Zoom/Teams/OBS/browsers`

The **only OS-specific layer is the virtual camera** (`native/sink/`). Everything else — capture,
transport, decode, control channel, UI — is platform-neutral. That single seam is why the Linux
port is an add-on, not a rewrite.

## Repo map

| Path | What | Language |
|---|---|---|
| `android/` | Camera2 capture, manual controls, encode, stream, WebSocket control server | Kotlin |
| `desktop/` | Tauri control app — React/TS UI + Rust backend (one codebase, Win + Linux) | TS + Rust |
| `native/` | Headless sidecar: receiver, `decoder` (ffmpeg), `frame-bus`, `sink` trait + impls | Rust (+ C/C++ FFI) |
| `native/sink/vcam-directshow` | Windows, Softcam (v1) | Rust/FFI |
| `native/sink/vcam-mediafoundation` | Windows, `MFCreateVirtualCamera` (v1) | Rust/FFI |
| `native/sink/vcam-v4l2loopback` | Linux, `/dev/videoN` (later phase) | Rust/FFI |
| `vendor/` | pinned upstream **MIT** sources (e.g. softcam) | — |

Current state: **skeleton only.** Crates/files compile-shaped with `TODO(phase-N)` markers; no
pipeline is wired yet.

## Build / run

- **Desktop frontend (works today, Node only):** `cd desktop && npm install && npm run dev`
- **Full desktop app (needs Rust):** `cd desktop && npm run tauri dev`
- **Native sidecar (needs Rust):** `cd native && cargo build`
- **Android (needs JDK 17+):** open `android/` in Android Studio (provisions the Gradle wrapper).

**Missing on this machine:** Rust/cargo, JDK 17+ (only JDK 8 present), adb, Android SDK. See the
root [README.md](README.md) prereq table.

## Rules that are easy to get wrong

1. **Stay MIT.** Only vendor permissively-licensed code into `vendor/` or the crates.
   - **Never use BestCam** (GPL-2.0) for the Media Foundation sink — use smourier/VCamSample (MIT).
   - **v4l2loopback is GPL but fine:** it's a *runtime* dependency (installed via RPM Fusion, talked
     to over V4L2 ioctls), never vendored — so it doesn't contaminate. Don't copy its source in.
   - Link the **LGPL** ffmpeg build, not a GPL one.
2. **Capability gating is mandatory.** Never assume a phone supports manual ISO/shutter/WB. Query
   `CameraCharacteristics`, report ranges over the control channel, and grey out unsupported controls.
3. **Windows v1 ships before any Linux work begins** (Phases 0–4, then L0–L3). De-risk order:
   prove `phone → virtual cam in Zoom` *first*; polish UI last.
4. **Real-time work lives in `native/`, not the webview.** Don't put decode/IPC/frame handling in
   React or the Tauri JS layer.
5. **Newest-wins frames.** This is a webcam — drop stale frames for latency; don't buffer for
   completeness.

## Conventions

- Rust: workspace at `native/Cargo.toml`; shared deps via `[workspace.dependencies]`; `rustfmt` +
  `clippy` (pinned in `rust-toolchain.toml`).
- Phase markers: tag unfinished work `// TODO(phase-N): …` so scope stays traceable to the plan.
- Attribution: anything reused goes in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) with its license.
