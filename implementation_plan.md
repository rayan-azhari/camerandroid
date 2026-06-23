# Implementation Plan — Antigravity Cam

**Antigravity Cam** turns an Android phone into a desktop webcam with full manual hardware
controls (ISO, shutter/exposure time, white balance, focus, resolution, zoom), comparable to
Reincubate Camo. **Windows 11 ships first; Fedora 44 (Linux) follows as a later phase** on the
same platform-abstracted core.

> This is a revised plan. It supersedes an earlier draft that scoped only "workspace
> initialization". The changes address the hardest/riskiest part of the system (delivering
> frames into a virtual camera across a process boundary), several omissions (camera-capability
> gating, the decode path, Android foreground-service requirements, licensing), and add a
> cross-platform abstraction so the Linux port is a drop-in later rather than a rewrite.

---

## 0. Decisions driving this plan

| Decision | Choice | Consequence |
|---|---|---|
| Build strategy | **Hybrid** — reuse proven MIT cores, build a new desktop UI | Don't re-solve streaming/virtual-cam IPC; spend effort on manual controls + UX |
| Virtual camera (Windows) | **Ship both** DirectShow (Softcam) **and** Media Foundation (`MFCreateVirtualCamera`) | Max app compatibility; ~2× Windows-side work, phased |
| Platforms | **Windows 11 first, then Fedora 44 (Linux) as a later phase** | Core is platform-abstracted *now* (sink trait + ffmpeg decoder); Linux work deferred until Windows v1 ships |
| v1 feature scope | **Manual ISO / shutter / WB / focus**, **Wi-Fi** transport | USB kept as the dev/de-risk transport (nearly free); audio + multi-device deferred |
| Distribution | **May distribute / open-source** | **Keep the whole project MIT.** Reuse only MIT components; avoid GPL *code* |

---

## 1. Feasibility & strategy

Feasible and well-trodden (Camo, DroidCam, Iriun, VCamdroid all do it). The strategy is **hybrid
reuse**, not greenfield:

- **Streaming + transport core** — adapt [VCamdroid](https://github.com/darusc/VCamdroid) (MIT:
  Camera2 + OpenGL + RTSP, ADB/Wi-Fi) and [vancamera](https://github.com/danielbolivar/vancamera)
  (MIT: ADB port-forward, mDNS discovery, hardware H.264, TLS).
- **Manual sensor controls** — port from
  [SimpleRawCamera](https://github.com/danopdev/SimpleRawCamera) (MIT, modern Camera2 manual AE /
  ISO / shutter / focus). [lcamera](https://github.com/PkmX/lcamera) is a *conceptual* reference
  only — it targets Android 5.0 / Nexus 5; read it, don't copy it.
- **Virtual cameras** — [Softcam](https://github.com/tshino/softcam) (MIT DirectShow virtual cam,
  already used by VCamdroid) for the legacy Windows path; [smourier/VCamSample](https://github.com/smourier/VCamSample)
  (MIT) as the reference for the `MFCreateVirtualCamera` path; **v4l2loopback** for Linux (see §8).
  **Do not use [BestCam](https://github.com/OneLimeStudio/BestCam) — it is GPL-2.0** and would
  force the whole project to GPL.
- **Desktop shell** — new **Tauri** app (React + TS + Rust). Tauri runs on **both Windows
  (WebView2) and Linux (WebKitGTK)**, so the UI is one codebase. The real-time work (decode, frame
  bus, virtual-cam feeding, adb/mDNS) lives in a **Rust/native sidecar**, not the webview.
- **Cross-platform seam** — the sidecar exposes a single `VirtualCameraSink` trait and a single
  `Decoder` trait. Windows backends ship in v1; the Linux backend (v4l2loopback) slots into the
  same traits later with no change to capture/transport/UI.

---

## 2. Architecture

The earlier draft drew `video feed → virtual camera` as one arrow. That arrow hides a **process
boundary**: a Windows virtual camera (DirectShow filter or MF source) is loaded **inside the
consuming app** (Zoom, Teams, the Windows Frame Server) — not inside our Tauri app. Frames must
therefore cross processes via **shared memory**. Making this explicit drives the whole design.
(On Linux the kernel module *is* that boundary — see §8 — which is why a clean sink trait pays off.)

```mermaid
graph TD
    subgraph Phone["Android Phone (Kotlin, Camera2)"]
        CAM[Camera2 capture session] --> ENC[MediaCodec H.264 / MJPEG encoder]
        ENC --> STR[Video streamer<br/>RTSP/TCP, Wi-Fi or USB]
        CTRL[Control server<br/>WebSocket] --> CAM
        CAM -. reports supported ranges .-> CTRL
        FGS[Foreground service<br/>type=camera] --- CAM
    end

    subgraph PC["Desktop (Tauri + native sidecar)"]
        subgraph Native["Native sidecar (Rust, cross-platform)"]
            RX[Receiver<br/>mDNS / adb-forward] --> DEC[Decoder trait<br/>ffmpeg/libav + HW accel]
            DEC --> BUS[(Frame Bus<br/>shared-memory ring)]
            CMD[Control commander] --> CTRL
        end
        subgraph UI["Tauri desktop app"]
            VIEW[React control UI<br/>sliders/dropdowns] --> CMD
            PREVIEW[Live preview] --> DEC
        end
        BUS --> SINK{{VirtualCameraSink trait}}
    end

    SINK -->|Windows v1| WIN[Softcam DirectShow + MF source]
    SINK -->|Linux later| LIN[v4l2loopback /dev/videoN]
    WIN --> APPS[Zoom / Discord / OBS / Teams / browsers]
    LIN --> LAPPS[Zoom / OBS / Firefox / Chrome]
```

**Key flows the draft omitted:**

1. **Decode path, standardized on ffmpeg.** The phone sends compressed video; the sidecar must
   **decode** to raw frames before any virtual cam can use them. Use **ffmpeg/libav** behind a
   `Decoder` trait — portable across Windows + Linux, with hardware accel per platform (D3D11VA/MF
   on Windows, VA-API on Fedora; NVDEC needs the proprietary driver). Software decode is fine for
   v1. (This replaces the draft's Windows-only "Media Foundation decoder" so Linux is a drop-in.)
   MJPEG is the simplest first cut (no inter-frame state, very low USB latency).
2. **Frame Bus (shared memory)** — one decoded-frame ring buffer; decode **once**, fan out to the
   sink(s) + preview. On Windows the cross-process readers are virtual-cam DLLs; on Linux the sink
   writes straight to the kernel device, so the bus stays purely internal there.
3. **`VirtualCameraSink` trait** — the one platform seam. Implementations: `directshow` + `mediafoundation`
   (Windows, v1), `v4l2loopback` (Linux, later). Capture, transport, decode, control, and UI are
   all platform-neutral.
4. **Control channel reports ranges** — the phone sends back `SENSOR_INFO_SENSITIVITY_RANGE`,
   `SENSOR_INFO_EXPOSURE_TIME_RANGE`, WB modes, focus range, supported resolutions/FPS, so the UI
   can set slider bounds and **disable controls the device doesn't support** (see §6).

---

## 3. Component reuse & licensing

Distribution is on the table, so the project stays **MIT**. Every required capability has an
MIT-licensed source (or a non-contaminating runtime dependency):

| Capability | Source | License | Use |
|---|---|---|---|
| Android streaming, ADB/Wi-Fi, Softcam glue | VCamdroid | MIT | Fork/adapt core |
| ADB port-forward, mDNS, H.264, TLS patterns | vancamera | MIT | Reference / adapt |
| Camera2 manual ISO/shutter/WB/focus | SimpleRawCamera | MIT | Port controls |
| DirectShow virtual camera (Windows) | Softcam | MIT | Vendor as-is |
| `MFCreateVirtualCamera` source (Windows) | smourier/VCamSample | MIT | Reference impl |
| Linux virtual camera | v4l2loopback | GPL-2.0 | **Runtime dependency only — not vendored** (see below) |
| Camera2 manual-control concepts | lcamera | (ancient) | Read only, don't copy |
| MF virtual cam | ~~BestCam~~ | **GPL-2.0** | **Avoid — would GPL the project** |

**Why v4l2loopback's GPL is fine:** unlike Softcam (whose *source we vendor* into the Windows
build — which is why its MIT license matters), v4l2loopback is **installed separately** by the
user from RPM Fusion and we only *talk to its `/dev/videoN` node* via standard V4L2 ioctls. That's
a runtime system dependency (like depending on the kernel itself), so it **does not contaminate**
our MIT code. Declare it a prerequisite (`Requires:` in the RPM), don't bundle it.

Action: add `THIRD_PARTY_NOTICES.md` and retain upstream MIT headers for any vendored code.

---

## 4. Workspace structure

```
camera/
├── .gitignore
├── README.md
├── LICENSE                          # MIT
├── THIRD_PARTY_NOTICES.md           # attributions for vendored MIT code
├── android/                         # Kotlin: Camera2 capture + manual controls + streamer + control server
├── desktop/                         # Tauri (React + TS) UI shell — one codebase, Windows + Linux
├── native/                          # Rust + C/C++ sidecar (cross-platform)
│   ├── frame-bus/                   # shared-memory ring abstraction
│   ├── decoder/                     # ffmpeg/libav Decoder trait (+ HW accel)
│   ├── sink/                        # VirtualCameraSink trait + platform impls:
│   │   ├── vcam-directshow/         #   Windows — Softcam (v1)
│   │   ├── vcam-mediafoundation/    #   Windows — MFCreateVirtualCamera (v1)
│   │   └── vcam-v4l2loopback/       #   Linux   — /dev/videoN (LATER PHASE)
│   └── packaging/
│       ├── windows/                 # MSIX/installer, virtual-cam registration
│       └── linux/                   # RPM spec, udev rules, MOK first-run helper (LATER PHASE)
└── vendor/                          # pinned upstream MIT sources (softcam, etc.) with licenses
```

(`native/` is split from `desktop/` because the virtual-cam backends and frame bus are long-lived
and process-independent — they must not be coupled to the webview lifecycle.)

---

## 5. Phased delivery

**Windows 11 ships fully (Phases 0–4) before any Linux work begins.** De-risk the unknowns first;
polish last.

### Windows track (v1)

- **Phase 0 — Pipe one frame (USB/MJPEG).** Phone → MJPEG over `adb forward` TCP → raw frames in a
  desktop window. *Exit: a live frame renders.*
- **Phase 1 — Into a virtual camera.** Frame Bus → **Softcam** → selectable as a camera in **Zoom**.
  *Exit: phone video appears in a real conferencing app.* ← biggest risk retired here.
- **Phase 2 — Manual controls + capability gating.** Camera2 manual ISO/shutter/WB/focus on the
  phone; WebSocket control channel; phone reports supported ranges; UI greys out unsupported
  controls. *Exit: changing ISO on the desktop visibly changes the feed.*
- **Phase 3 — Wi-Fi + H.264.** mDNS discovery, hardware H.264 encode/decode (ffmpeg), jitter
  handling, TLS. *Exit: wireless feed at acceptable latency.*
- **Phase 4 — Second virtual cam + UI polish + ship.** `MFCreateVirtualCamera` source
  (VCamSample-derived) reading the same Frame Bus; premium dark-mode Tauri UI; device status cards.
  *Exit: works in both DirectShow and MF apps; Windows v1 released.*

### Linux track (Fedora 44 — only after Windows v1 ships)

Because capture/transport/decode/UI are already platform-neutral, this track only adds a sink + the
Fedora install story. The early risk to retire is **Secure Boot module signing**, not frame delivery.

- **Phase L0 — v4l2loopback spike under Secure Boot.** Install `akmod-v4l2loopback` (RPM Fusion),
  enroll the akmods MOK key, write one frame to `/dev/video10` from the sidecar, confirm it's
  selectable in Firefox/Zoom on a Secure-Boot-on Fedora 44 box. *Exit: the Fedora signing path works
  end-to-end.* ← biggest Linux risk retired here.
- **Phase L1 — `vcam-v4l2loopback` sink.** Implement the `VirtualCameraSink` trait against the V4L2
  device (`VIDIOC_S_FMT` + frame writes). Reuse Frame Bus/decoder/transport/UI unchanged.
- **Phase L2 — Fedora packaging & first-run.** Tauri `.rpm`; `Requires: akmod-v4l2loopback`;
  ship udev rules for non-root adb; guided MOK-enrollment + reboot step in first-run setup.
  (Avoid Flatpak — it can't install kernel modules and sandboxes `/dev/video*`.)
- **Phase L3 — Verify on Wayland & release.** Confirm preview + controls under the Fedora 44
  Wayland session; verify in Firefox/Chrome/Zoom/OBS. *Exit: Linux v1 released.*

---

## 6. Android specifics (must-haves the draft missed)

- **Capability gating is mandatory.** Manual controls require
  `INFO_SUPPORTED_HARDWARE_LEVEL = FULL`, or `LIMITED` + `REQUEST_AVAILABLE_CAPABILITIES`
  containing `MANUAL_SENSOR` / `MANUAL_POST_PROCESSING`. Query at startup; send ranges
  (`SENSOR_INFO_SENSITIVITY_RANGE`, `SENSOR_INFO_EXPOSURE_TIME_RANGE`, available WB modes,
  `LENS_INFO_MINIMUM_FOCUS_DISTANCE`) to the desktop. Budget phones may expose none of these —
  degrade gracefully.
- **Manual control keys:** disable auto (`CONTROL_AE_MODE=OFF`, `CONTROL_AWB_MODE=OFF`,
  `CONTROL_AF_MODE=OFF`), then set `SENSOR_SENSITIVITY` (ISO), `SENSOR_EXPOSURE_TIME` (shutter),
  `COLOR_CORRECTION_GAINS` (RGGB white balance), `LENS_FOCUS_DISTANCE`.
- **Foreground service `type="camera"`** (mandatory on Android 14+) so capture survives backgrounding;
  runtime `CAMERA` permission; handle thermal throttling and encoder backpressure.

The Android app is **100% platform-neutral** — identical for Windows and Linux hosts.

---

## 7. Windows specifics (v1)

- **Frame Bus** — shared-memory ring (named file-mapping); single writer (decoder), multiple
  cross-process readers (the virtual-cam DLLs loaded into Zoom/Teams/etc.).
- **Softcam (DirectShow)** — vendor `vendor/softcam`; feed frames via its sender API. Broadest app
  reach (Zoom, Discord, OBS, browsers).
- **MF source (`MFCreateVirtualCamera`)** — derive from VCamSample; appears in Windows Camera /
  Teams / Frame-Server apps. Neither backend is universal alone — that's why we ship both.
- **Decoder** — shared ffmpeg (§2) with D3D11VA/MF hardware accel.
- **Preview** — render in a native child window/overlay or loop one MJPEG stream into a `<video>`;
  **don't decode twice**.
- **Transport caveat** — `adb forward` (USB) requires Developer Options + USB debugging. Fine for
  dev (Phase 0/1); Wi-Fi (Phase 3) is the user-facing transport per scope.

---

## 8. Cross-platform / Linux (Fedora 44)

Only the virtual-camera layer is OS-specific; the table below shows why the port is small.

| Layer | Windows 11 | Fedora 44 | Portability |
|---|---|---|---|
| Android app | unchanged | unchanged | ✅ identical |
| Transport (Wi-Fi mDNS / USB adb) | adb.exe, Bonjour | `android-tools`, Avahi | ✅ swap discovery lib |
| Decoder | ffmpeg + D3D11VA/MF | ffmpeg + VA-API | ✅ same `Decoder` trait |
| Tauri UI shell | WebView2 | WebKitGTK | ✅ one codebase |
| Frame Bus | named file-mapping | POSIX `shm`/`memfd` | ✅ Rust wraps both |
| **Virtual camera** | Softcam + MF | **v4l2loopback** | ❌ new `VirtualCameraSink` impl |

**v4l2loopback is simpler than Windows in one key way.** Linux has no DirectShow/MF. v4l2loopback
is a kernel module that creates a virtual `/dev/videoN` that every V4L2 app reads as a normal
webcam. The **kernel module is the IPC** — you just open the node, `VIDIOC_S_FMT`, and write
decoded frames (YUYV/MJPEG); ffmpeg can even target it directly (`-f v4l2 /dev/video10`). No DLL
injected into the consumer, no per-consumer shared memory.

**The one real Fedora friction — Secure Boot module signing.** Fedora enables Secure Boot by
default, so an unsigned out-of-tree module is rejected (`modprobe: ERROR: could not insert
'v4l2loopback': Key was rejected by service`). The established fix: install `akmod-v4l2loopback`
from **RPM Fusion**, enroll the akmods MOK key once
(`mokutil --import /etc/pki/akmods/certs/public_key.der`, reboot, confirm in the MOK manager);
akmods then auto-signs on every kernel update. First-run setup **must** guide the user through this
reboot/BIOS-prompt step.

**Minor Fedora items:** non-root USB needs udev rules (ship a `.rules` file) — Wi-Fi avoids this
and is the v1 transport anyway; Fedora 44 is Wayland-default (fine for Tauri/WebKitGTK); mDNS via
Avahi.

**Forward-looking (v2, not now):** the Linux video stack is migrating to **PipeWire camera** via
the xdg-desktop-portal — no kernel module, no Secure Boot dance (Firefox already uses the PipeWire
camera backend on Fedora). App coverage is still partial, so **v4l2loopback is the right v1 target**;
PipeWire would slot into the same `VirtualCameraSink` trait later.

---

## 9. Risks & mitigations

| Risk | Mitigation |
|---|---|
| Virtual-cam IPC is the hard part (Windows) | Retire it in Phase 1 before building anything else |
| Phone lacks manual controls | Capability gating + graceful degradation (§6) |
| Wi-Fi latency/jitter | USB-first dev path; H.264 + jitter buffer; keep USB as fallback |
| Shipping two virtual cams doubles Windows work | Both read one Frame Bus; MF backend deferred to Phase 4 |
| Linux Secure Boot rejects the module | Retire in Phase L0; guided MOK enrollment in first-run setup |
| Platform code creeps into shared layers | `VirtualCameraSink`/`Decoder` traits are the only seams; enforce in review |
| GPL contamination | MIT-only *vendored* code; v4l2loopback is runtime-only; VCamSample not BestCam |

---

## 10. Verification plan

**Windows:** (P0) live frame renders over USB; (P1) selectable in Zoom via Softcam; (P2) ISO/shutter/
WB/focus changes the feed and unsupported controls are disabled on a known-limited device; (P3)
wireless via mDNS at target < ~150 ms; (P4) works in both a DirectShow app (Zoom) and an MF app
(Windows Camera), UI polished.

**Linux:** (L0) module loads and signs under Secure Boot, frame visible in Firefox on Fedora 44;
(L1) sink streams the live feed to `/dev/videoN`; (L2) RPM installs with the akmod dependency and
first-run MOK guidance; (L3) verified in Firefox/Chrome/Zoom/OBS under Wayland.

Per-component build checks: `android/` compiles via Gradle CLI; Tauri app boots on both OSes; native
sidecar builds (Cargo + C/C++).

---

## 11. Out of scope

Audio / virtual microphone (needs a separate kernel/APO virtual audio driver on Windows, a virtual
PipeWire/ALSA sink on Linux), multi-device switching, macOS hosts, PipeWire-camera sink (v2). The
architecture (Frame Bus, capability-driven UI, `VirtualCameraSink` trait) leaves room to add these
later.
