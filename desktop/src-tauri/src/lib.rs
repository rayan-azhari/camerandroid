//! Tauri backend for the Antigravity Cam desktop app.
//!
//! Responsibilities (filled in across phases): launch/manage the native sidecar, expose `#[tauri::command]`
//! handlers for the UI (connect device, set ISO/shutter/WB/focus/resolution), and relay the phone's
//! reported capabilities back to the React UI for control gating.

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        // TODO(phase-0+): .setup(|app| { spawn sidecar }) and .invoke_handler(tauri::generate_handler![...])
        .run(tauri::generate_context!())
        .expect("error while running Antigravity Cam");
}
