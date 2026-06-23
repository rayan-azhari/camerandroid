# Third-Party Notices

Antigravity Cam is MIT-licensed. It reuses, adapts, or depends on the components below.
This file tracks attribution and licensing obligations.

## Vendored / adapted source (must be MIT-compatible)

Code copied into or directly adapted within this repository **must** be permissively
licensed. Retain upstream copyright headers and list the component here.

| Component | Upstream | License | How used |
|---|---|---|---|
| Softcam | https://github.com/tshino/softcam | MIT | DirectShow virtual camera (Windows) — vendored under `vendor/` |
| VCamSample | https://github.com/smourier/VCamSample | MIT | Reference for `MFCreateVirtualCamera` source (Windows) |
| VCamdroid | https://github.com/darusc/VCamdroid | MIT | Reference for Camera2 capture + streaming + Softcam glue |
| vancamera | https://github.com/danielbolivar/vancamera | MIT | Reference for ADB port-forward, mDNS, H.264, TLS |
| SimpleRawCamera | https://github.com/danopdev/SimpleRawCamera | MIT | Source of Camera2 manual ISO/shutter/WB/focus controls |

> **lcamera** (https://github.com/PkmX/lcamera) is consulted as a *conceptual* reference for the
> Camera2 manual-control APIs only. No code is copied from it (it targets Android 5.0 / Nexus 5).
>
> **BestCam** (https://github.com/OneLimeStudio/BestCam) is **GPL-2.0 and intentionally NOT used.**
> Use VCamSample (MIT) for the Media Foundation path instead, to keep this project MIT.

## Runtime system dependencies (not vendored — no license contamination)

These are installed by the user/OS and communicated with over stable interfaces (device nodes,
APIs). They do **not** affect this project's MIT license.

| Component | License | Interface | Platform |
|---|---|---|---|
| v4l2loopback | GPL-2.0 | V4L2 ioctls on `/dev/videoN` | Linux (Fedora — `akmod-v4l2loopback` from RPM Fusion) |
| FFmpeg / libav | LGPL/GPL (build-dependent) | Decoder API | All — link the LGPL build to stay permissive |
| Windows Media Foundation / DirectShow | Microsoft (OS) | System API | Windows |

> Note on FFmpeg: link against an **LGPL** build (no GPL-only components such as `--enable-gpl`
> codecs) to keep distribution MIT-friendly, or rely on the OS decoders.
