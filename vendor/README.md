# vendor/

Pinned upstream **MIT** sources copied in at a known revision (not git submodules, so the build is
self-contained and auditable). Each must keep its original LICENSE file and be listed in
[../THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md).

Planned:

- `softcam/` — https://github.com/tshino/softcam (MIT) — DirectShow virtual camera (Windows, Phase 1).

Do **not** vendor GPL code here (e.g. BestCam, or v4l2loopback's source) — it would contaminate the
project's MIT license. v4l2loopback is a *runtime* dependency installed via RPM Fusion, not vendored.
