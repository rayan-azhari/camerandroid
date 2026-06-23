# Linux packaging (Fedora 44 — later phase)

Holds the Fedora packaging + first-run helpers (Phase L2):

- **RPM spec** for the Tauri app + sidecar, with `Requires: akmod-v4l2loopback`.
- **udev rules** (`*.rules`) granting non-root access to the phone over USB (adb).
- **MOK first-run helper** — guides the user through enrolling the akmods signing key so
  v4l2loopback loads under Secure Boot:
  ```
  sudo mokutil --import /etc/pki/akmods/certs/public_key.der
  # set a one-time password, reboot, confirm in the MOK manager (blue screen)
  ```

> Do **not** ship as a Flatpak: it cannot install the v4l2loopback kernel module and sandboxes
> `/dev/video*`. A native RPM (or tarball) is the honest packaging here.

Nothing here yet — populated in the Linux track. See implementation_plan.md §8 / Phase L2.
