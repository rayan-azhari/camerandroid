# Antigravity Cam

Use an Android phone as a desktop webcam with **full manual hardware controls** — ISO, shutter /
exposure time, white balance, focus, resolution, zoom — comparable to Reincubate Camo.

- **Windows 11** ships first; **Fedora 44 (Linux)** follows as a later phase on the same core.
- Open source, **MIT** licensed.

See [implementation_plan.md](implementation_plan.md) for the full architecture, phasing, and
decisions. This README covers repo layout and getting set up.

---

## Repository layout

```
camera/
├── android/     # Kotlin app: Camera2 capture + manual controls + streamer + control server
├── desktop/     # Tauri (React + TS) UI shell — one codebase, Windows + Linux
├── native/      # Rust sidecar: receiver, ffmpeg decoder, frame bus, virtual-camera sinks
│   ├── frame-bus/                 # shared-memory ring abstraction
│   ├── decoder/                   # ffmpeg/libav Decoder trait
│   ├── sink/                      # VirtualCameraSink trait + platform impls
│   │   ├── vcam-directshow/       #   Windows — Softcam (v1)
│   │   ├── vcam-mediafoundation/  #   Windows — MFCreateVirtualCamera (v1)
│   │   └── vcam-v4l2loopback/     #   Linux   — /dev/videoN (later phase)
│   └── app/                       # sidecar binary (RX → decode → bus → sink)
└── vendor/      # pinned upstream MIT sources (softcam, …)
```

The one platform seam is `native/sink/` (the `VirtualCameraSink` trait). Capture, transport,
decode, control, and UI are platform-neutral — which is what makes the Linux port a later add-on
rather than a rewrite.

---

## Prerequisites

This machine was checked during workspace init. Status:

| Tool | Needed for | Status here | Install |
|---|---|---|---|
| git | everything | ✅ 2.45 | — |
| Node.js ≥ 20 + npm | `desktop/` frontend & Tauri CLI | ✅ v24 / npm 11 | — |
| **Rust (stable) + cargo** | `native/` sidecar **and Tauri backend** | ❌ **missing** | https://rustup.rs |
| **JDK 17+** | `android/` (Gradle / Android Studio) | ⚠️ **only JDK 8 found** | https://adoptium.net (Temurin 17) |
| Android SDK + Android Studio | building/running the Android app | ❌ missing | https://developer.android.com/studio |
| **adb** (platform-tools) | USB transport (Phase 0/1) | ❌ **missing** | bundled with Android SDK, or platform-tools zip |
| Tauri system deps | Tauri build | varies | https://tauri.app/start/prerequisites |

> Until **Rust** is installed, the `native/` sidecar and the Tauri shell won't build. The Vite
> frontend in `desktop/` can still run on its own (`npm install && npm run dev`) for UI work.
> Until **JDK 17+** is installed, the Android project won't build.

---

## Getting started

### Desktop frontend (works today — Node only)
```bash
cd desktop
npm install
npm run dev        # opens the UI in a browser at the Vite dev URL
```

### Full desktop app (after installing Rust + Tauri prereqs)
```bash
cd desktop
npm install
npm run tauri dev  # runs the Tauri window backed by the Rust sidecar
```

### Native sidecar (after installing Rust)
```bash
cd native
cargo build
```

### Android app (after installing JDK 17+ and Android Studio)
Open `android/` in Android Studio (it provisions the Gradle wrapper), or from the CLI once a
wrapper exists: `cd android && ./gradlew assembleDebug`.

---

## Roadmap (see implementation_plan.md §5)

**Windows v1:** Phase 0 (USB/MJPEG frame to a window) → Phase 1 (Softcam virtual cam in Zoom) →
Phase 2 (manual controls + capability gating) → Phase 3 (Wi-Fi + H.264) → Phase 4 (MF virtual cam
+ UI polish).

**Linux (later):** Phase L0 (v4l2loopback under Secure Boot) → L1 (sink impl) → L2 (RPM + MOK
first-run) → L3 (Wayland verify).

## License

MIT — see [LICENSE](LICENSE). Third-party attributions and the licensing rationale (why
v4l2loopback's GPL does not contaminate this project, why BestCam is avoided) are in
[THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
