import { useState } from "react";

/**
 * Antigravity Cam — desktop control UI (skeleton).
 *
 * This is a static layout of the intended control surface: live preview + manual sensor controls.
 * Controls are disabled until a device is connected and the native sidecar reports its capabilities
 * (capability gating — see implementation_plan.md §6). No backend is wired yet; this renders today
 * via `npm run dev`.
 */

type ControlSpec = {
  key: string;
  label: string;
  unit: string;
  min: number;
  max: number;
  step: number;
  value: number;
};

// Placeholder ranges — real bounds come from the phone over the control channel.
const CONTROLS: ControlSpec[] = [
  { key: "iso", label: "ISO", unit: "", min: 50, max: 3200, step: 50, value: 400 },
  { key: "shutter", label: "Shutter", unit: "µs", min: 125, max: 100000, step: 125, value: 8000 },
  { key: "wb", label: "White balance", unit: "K", min: 2500, max: 8000, step: 100, value: 5500 },
  { key: "focus", label: "Focus", unit: "dpt", min: 0, max: 10, step: 0.1, value: 2 },
];

export default function App() {
  const [connected] = useState(false);

  return (
    <div className="app">
      <header className="topbar">
        <span className="brand">Antigravity&nbsp;Cam</span>
        <span className={`status ${connected ? "on" : "off"}`}>
          {connected ? "Device connected" : "No device connected"}
        </span>
      </header>

      <main className="layout">
        <section className="preview" aria-label="Live preview">
          {connected ? null : <p className="hint">Connect your phone over USB or Wi-Fi to begin.</p>}
        </section>

        <aside className="controls">
          <h2>Manual controls</h2>
          {CONTROLS.map((c) => (
            <label className="control" key={c.key}>
              <span className="control-label">
                {c.label}
                <em>
                  {c.value}
                  {c.unit && ` ${c.unit}`}
                </em>
              </span>
              <input
                type="range"
                min={c.min}
                max={c.max}
                step={c.step}
                defaultValue={c.value}
                disabled={!connected}
              />
            </label>
          ))}
          <p className="note">
            Controls unlock once the phone reports which it supports. Unsupported controls stay
            disabled.
          </p>
        </aside>
      </main>
    </div>
  );
}
