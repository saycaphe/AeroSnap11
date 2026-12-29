# AeroSnap11 User Guide (v1.1.0-beta.1)

**AeroSnap11** is a lightweight Windows 11-inspired window snapping, shared-edge H+V resizing, and multi-monitor layout recovery utility for **Windows 7 SP1, Windows 8.1, Windows 10, and Windows 11** in a single **~47.5 KiB** pure `#![no_std]` Rust binary (`~2 MB` Private RAM, zero runtime dependencies).

> 🇻🇳 **Vietnamese User Guide:** [HUONG-DAN-SU-DUNG.md](HUONG-DAN-SU-DUNG.md)

---

## 1. Mouse Workflows

1. **Top-Edge Drag Snap Bar (No Shift Key Needed):**
   - Drag any window title bar up into the top-center strip of any screen → the translucent Snap Zone overlay opens automatically.
   - Drop onto Zone `1..4` to snap; press `Esc` to cancel. *(`Shift + Drag` also works anywhere on any monitor.)*
2. **Synchronized Shared-Edge Split Resize (H + V, 2-Window & 3-Window T-Junctions):**
   - **Visual Hover Splitter (`↔` / `↕`):** Hover an unoccluded shared seam between flush windows → a DPI-scaled divider handle pops up automatically. Drag it to resize all connected seam windows (including 3-window T-junctions) live even when `DragFullWindows = 0`, respecting each app's real minimum size and never popping through Maximized or borderless fullscreen apps.
   - **Direct Border Drag Sync:** Dragging a window's border directly synchronizes flush neighbors (live when `DragFullWindows = 1`, or on release when `DragFullWindows = 0`; dragging back to origin or cancelling with `Esc` cleanly restores neighbors).
3. **No Auto-Reflow:** Minimizing 1 window keeps the remaining windows at their exact size and position.

---

## 2. Multi-Topology Display Memory

AeroSnap11 stores up to **8 distinct monitor topologies** in RAM (up to **64 windows** per snapshot) plus a dedicated **Manual Save slot** (never overwritten by the 2.5s auto-capture), protecting layouts across:
1. **Lock Screen (`Win+L`) → Unlock** (`WTS_SESSION_LOCK / UNLOCK`)
2. **Monitor DPMS Sleep → Wake** (`GUID_CONSOLE_DISPLAY_STATE` on Win8+ & `GUID_MONITOR_POWER_ON` on Win7 SP1)
3. **System Sleep / Hibernate → Resume** (`PBT_APMSUSPEND / RESUME`)
4. **External Monitor Disconnect → Reconnect** (`WM_DISPLAYCHANGE`):
   - Restores **only** on an exact topology signature match (never reuses a different dock's layout just because both have 2 monitors).
   - Verifies `(HWND, PID, ProcessCreationTime)` so recycled handles are never touched, and restores `WINDOWPLACEMENT` (`rcNormalPosition`) cleanly for maximized windows.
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
| `Win + Alt + F1` | Open built-in Quick Help, connected monitors & Hook/WTS/DPMS status |

---

## 4. Hardened System Installation (`Program Files` + ACL + Manifest Uninstall)

Run in **Administrator PowerShell**:
```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\install-system.ps1
```
Installs into **`C:\Program Files\AeroSnap11\`** with hardened ACLs (`SYSTEM` & `Administrators` Full Control, `Users` Read+Execute only), SHA-256 verification, automatic rollback on error, and an `AtLogon` Scheduled Task (`RunLevel = Highest`; requires an Administrator user account to manage elevated windows).

Safe manifest-driven uninstall (deletes ONLY AeroSnap11-installed files, never user data):
```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\uninstall-system.ps1
```

## 5. Verification Status & Known Limits
- **Verified live on hardware:** Windows 10 Build 19045 mixed-DPI dual-monitor (`1920×1080 125%` + `1440×2560 Portrait 100%`, `DragFullWindows = 0`).
- **Windows 7 SP1 / 8.1 / 11:** Verified at PE/API level (`6.01` subsystem, 5 core Win7 DLLs, `GUID_MONITOR_POWER_ON`, `Shcore.dll` PMv1 fallback); **not yet tested on physical Win7/8.1/11 machines**.
- Snapshots live in RAM (up to 64 windows × 8 topologies, cleared on process exit); does not integrate with Windows Shell's Maximize-button hover menu, Snap Assist, Taskbar Snap Groups, or Alt+Tab/Task View.
