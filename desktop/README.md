# desktop/ — Antigravity Cam control app

Tauri (React + TypeScript + Rust) app: live preview + manual control UI. One codebase for Windows
(WebView2) and Linux (WebKitGTK).

## Run

**Frontend only (works today — Node is installed):**
```bash
npm install
npm run dev          # http://localhost:1420
```
Renders the control UI in a browser for layout/UX work. No device/backend.

**Full app (after installing Rust + Tauri system prerequisites):**
```bash
npm install
npm run tauri dev
```

## Prerequisites for the full app

- **Rust (stable) + cargo** — https://rustup.rs (currently **not installed** on this machine).
- **Tauri system deps** — https://tauri.app/start/prerequisites (on Windows: WebView2 + MSVC build
  tools).
- **App icons** — none are committed yet. Generate them before bundling: `npm run tauri icon path/to/icon.png`
  (and re-populate `bundle.icon` in `src-tauri/tauri.conf.json`).

## Layout

- `src/` — React + TS frontend (`App.tsx` is the control surface; `styles.css` the dark theme).
- `src-tauri/` — Rust backend: manages the native sidecar and exposes commands to the UI.

The heavy real-time work (decode, frame bus, virtual-camera feeding, adb/mDNS) lives in
[`../native/`](../native), **not** in the webview.
