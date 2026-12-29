# AeroSnap11 User Guide (v1.0.0)

**AeroSnap11** brings the complete **Windows 11 (21H2–24H2) multi-window & multi-monitor engine** to **Windows 7 SP1, Windows 8.1, Windows 10, and Windows 11** in a single **~35.5 KiB** pure `#![no_std]` Rust binary (`~2 MB` RAM, `0%` idle CPU).

> 🇻🇳 **Vietnamese User Guide:** [HUONG-DAN-SU-DUNG.md](HUONG-DAN-SU-DUNG.md)

---

## 1. Mouse Workflows (Windows 11 Parity)

1. **Top-Edge Drag Snap Bar (Win11 22H2 — No Shift Key Needed):**
   - Drag any window title bar up into the top-center strip of any screen → the translucent Snap Zone overlay opens automatically.
   - Drop onto Zone `1..4` to snap `0px` flush; press `Esc` to cancel.
   - *(`Shift + Drag` also works anywhere on any monitor at any time.)*
2. **Synchronized Shared-Edge Split Resize (Win11 Snap Groups — Horizontal & Vertical):**
   - When 2+ windows sit flush edge-to-edge (columns on Landscape displays, rows on Portrait displays, or 2×2 Quadrants), drag their **shared edge** → both adjacent windows resize together in real time at `60 FPS` with zero gap!
3. **No Auto-Reflow:** Minimizing 1 window in a 3-window layout keeps the remaining 2 windows at their exact size and position.

---

## 2. Multi-Topology Display Memory (Win11 21H2 Backport for Win7 / Win10)

AeroSnap11 independently remembers up to **4 multi-monitor topologies** and automatically preserves + restores window positions across **all 4 disconnect events**:
1. **Lock Screen (`Win+L`) → Unlock** (`WTS_SESSION_LOCK / UNLOCK`)
2. **Monitor DPMS Sleep → Wake** (`GUID_CONSOLE_DISPLAY_STATE`)
3. **System Sleep / Hibernate → Resume** (`PBT_APMSUSPEND / RESUME`)
4. **External Monitor Disconnect → Reconnect** (`WM_DISPLAYCHANGE`) — with optional **Minimize windows when a monitor is disconnected** so your laptop screen stays tidy until you plug back in!
- Press **`Win + Alt + Home`** anytime for instant manual restore.

---

## 3. Complete Hotkeys

| Shortcut | Action |
|---|---|
| `Win + Z` *(or `Win + Alt + Z`)* | Open interactive **Snap Flyout** (`1..4` or click zone; `↑` cycle layout; `Esc` cancel) |
| `Win + Alt + 1 / 2 / 3 / 4` | Snap active window straight to Zone 1–4 |
| `Win + Alt + Left / Right` | Move to previous / next zone on current monitor |
| `Win + Alt + Up` | Cycle layout for the active monitor's orientation (Landscape or Portrait) |
| `Win + Alt + Enter` | Toggle Maximize / Restore |
| `Win + Alt + Shift + ← / →` | Move & snap to Left / Right monitor |
| `Win + Alt + Down` *(or `PageUp/PageDown`)* | Jump straight to Next / Previous monitor |
| `Win + Alt + G` | **Raise Snap Group:** Bring all connected flush windows to front together |
| `Win + Alt + S` | **Swap Windows:** Swap active window with adjacent flush neighbor |
| `Win + Alt + T` | **Always-on-Top:** Toggle `HWND_TOPMOST` pin on active window |
| `Win + Alt + Home` | Restore saved multi-monitor window layout immediately |
| `Win + Alt + F1` | Open built-in Quick Help & connected monitors diagnostics |

---

## 4. Native System Background Installation (Win7 SP1 / 10 / 11)

Run in **Administrator PowerShell**:
```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\install-system.ps1
```
Installs into `C:\ProgramData\AeroSnap11\` as a native `AtLogon` Task Scheduler entry with **Highest** privileges (allowing AeroSnap11 to snap, split-resize, and restore even Administrator windows). Run `uninstall-system.ps1` to remove cleanly.
