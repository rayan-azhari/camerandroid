# Windows packaging

Holds the Windows installer/registration glue (Phase 1 & 4):

- Registering the **Softcam** DirectShow filter (COM `regsvr32`-style registration of the vendored
  MIT DLL).
- Registering the **`MFCreateVirtualCamera`** media source (Phase 4).
- MSIX / installer config for the bundled Tauri app + sidecar.

Nothing here yet — populated when the Windows sinks are implemented.
