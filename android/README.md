# android/ — Antigravity Cam capture app

Native Kotlin app (Camera2) that captures, applies manual sensor controls, encodes, and streams to
the desktop, with a WebSocket control channel. **Platform-neutral** — identical for Windows and
Linux hosts.

## Build prerequisites

- **JDK 17+** (this machine currently has only JDK 8 — install Temurin 17).
- **Android Studio** (recommended) or the Android SDK + command-line tools.

> There is no Gradle wrapper (`gradlew`) checked in yet — generating it needs Gradle/Android Studio.
> Easiest path: open this `android/` folder in **Android Studio**, which provisions the wrapper and
> SDK automatically. Afterwards: `./gradlew assembleDebug`.

## Source map

| File | Role | Phase |
|---|---|---|
| `MainActivity.kt` | permissions, preview, status UI | 0 |
| `service/CaptureService.kt` | foreground service (type=camera) owning the pipeline | 0 |
| `camera/Camera2Controller.kt` | capture session + manual ISO/shutter/WB/focus + capability query | 2 |
| `stream/VideoStreamer.kt` | MediaCodec encode + USB/Wi-Fi transport | 0 / 3 |
| `control/ControlServer.kt` | WebSocket control channel (commands + reported ranges) | 2 |

Reference code (all MIT): VCamdroid, vancamera (streaming/transport); SimpleRawCamera (manual
controls). See [../THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md).
