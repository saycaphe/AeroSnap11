# AeroSnap11

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Target OS](https://img.shields.io/badge/Windows-7%20SP1%20%7C%208.1%20%7C%2010%20%7C%2011-0078D6.svg)](#os-compatibility--verification-matrix)
[![Pure Rust no_std](https://img.shields.io/badge/Pure%20Rust%20no__std-~47.5%20KiB%20%7C%20~2%20MB%20RAM-orange.svg)](#architecture)

**A lightweight Windows 11-inspired window snapping, shared-edge H+V resizing, and multi-monitor layout recovery utility for Windows 7 SP1 through Windows 11**, compiled to a single **~47.5 KiB** pure `#![no_std]` Rust executable (`~2 MB` Private RAM, zero external dependencies).

Tiện ích **chia vùng `0px`, kéo mép chung H+V và khôi phục bố cục đa màn hình lấy cảm hứng từ Windows 11**, chạy siêu nhẹ (`~47.5 KiB`, `~2 MB` RAM, không phụ thuộc runtime) dành cho **Windows 7 SP1, 8.1, 10 và 11** — mã nguồn mở miễn phí MIT.

> 📥 **Free Download / Tải về miễn phí:** [**GitHub Releases**](https://github.com/saycaphe/AeroSnap11/releases)
> 📖 **User Guides / Hướng dẫn chi tiết:**
> - 🇻🇳 **Tiếng Việt:** [HUONG-DAN-SU-DUNG.md](HUONG-DAN-SU-DUNG.md)
> - 🇬🇧 **English:** [USER-GUIDE.md](USER-GUIDE.md)

---

## Core Capabilities

1. **Multi-Monitor Snap Zones (Landscape + Portrait):** Auto-detects horizontal (`width >= height`, 6 column layouts) and vertical rotated (`height > width`, 6 row/stack layouts) monitors with DWM shadow compensation (clamped safely at inter-monitor boundaries to avoid cross-monitor bleed & mixed-DPI distortion).
2. **Top-Edge Drag Snap Bar (No Shift Needed):** Drag a window title bar to the top-center strip of any screen to open the Snap Zone overlay (`Shift + Drag` also works anywhere).
3. **Interactive Snap Flyout (`Win + Z` / `Win + Alt + Z`):** Visual zone picker — click any zone or press `1..4` (`↑` cycles layout, `Esc` cancels).
4. **Shared-Edge Synchronized Split Resize (H + V, 2-Window & 3-Window T-Junctions):**
   - **Visual Hover Splitter (`↔` / `↕`):** Hover a visible, unoccluded shared seam to grab the DPI-scaled Win11-style divider pill — resizes all connected seam windows (including 3-window T-junctions) live even when `DragFullWindows = 0`, while respecting each app's real minimum size and blocking background seams behind Maximized/Fullscreen windows.
   - **Direct Border Drag Sync:** Dragging a window border directly synchronizes flush neighbors (live when `DragFullWindows = 1`, or cleanly on release when `DragFullWindows = 0`, and restores neighbors if dragged back to origin or cancelled with `Esc`).
5. **Multi-Topology Display Memory & Auto-Restore:** Remembers up to **8** distinct monitor topologies (up to **64** windows per snapshot, RAM-only) + a dedicated **Manual Save slot** separate from the 2.5s auto-capture. Protects against `Win+L` Lock, DPMS Monitor-Off (`GUID_CONSOLE_DISPLAY_STATE` on Win8+ & `GUID_MONITOR_POWER_ON` on Win7 SP1), Sleep/Hibernate, and monitor disconnect/reconnect — verifying `(HWND, PID, ProcessCreationTime)` and preserving `WINDOWPLACEMENT` (`rcNormalPosition`) for maximized windows.
6. **Minimize Windows on Monitor Disconnect:** Optionally minimizes windows belonging to an unplugged external monitor (area-visibility check) and restores them when the exact same topology reconnects.
7. **Snap Group Raise (`Win + Alt + G`) & Flush Window Swap (`Win + Alt + S`):** Raise all connected flush windows together, or swap positions with an adjacent flush neighbor.
8. **Always-on-Top Pin (`Win + Alt + T`):** Toggle `HWND_TOPMOST` on any top-level application window.

*Scope note: AeroSnap11 is an independent lightweight Win32 utility — it does **not** hook Windows Shell's Maximize-button hover menu, Snap Assist app suggestions, Taskbar thumbnail Snap Groups, or Alt+Tab/Task View shell integration.*

---

## OS Compatibility & Verification Matrix

| OS | PE & API Design | Runtime Verification Status |
|---|---|---|
| **Windows 10 (Build 19045)** | Per-Monitor DPI v2, `GUID_CONSOLE_DISPLAY_STATE`, DWM compensation | **Verified live** on dual mixed-DPI (`1920×1080 125%` + `1440×2560 Portrait 100%`, `DragFullWindows=0`) |
| **Windows 11 (21H2–24H2)** | Per-Monitor DPI v2, `Win+Alt+Z` universal flyout | Compatible by API design *(not yet tested on physical Win11 machine)* |
| **Windows 8.1 x64** | Dynamic `Shcore.dll` Per-Monitor DPI v1 fallback | Compatible by API design *(not yet tested on physical Win8.1 machine)* |
| **Windows 7 SP1 x64** | PE subsystem `6.01`, strictly 5 Win7 DLLs, `GUID_MONITOR_POWER_ON` DPMS fallback, `System32` DLL loading | Binary/ABI verified (`dumpbin`); **not yet tested on physical Win7 SP1 machine** |

---

## Hotkey Reference / Bảng Phím Tắt Nhanh

| Shortcut | Action (EN) | Tác dụng (VI) |
|---|---|---|
| `Win + Z` *(or `Win + Alt + Z`)* | Open interactive Snap Flyout (`1–4` / Click) | Mở khung chọn vùng trực quan (`1–4` / Click) |
| `Win + Alt + 1 / 2 / 3 / 4` | Snap active window straight to Zone 1–4 | Đưa cửa sổ vào Vùng 1–4 |
| `Win + Alt + Left / Right` | Move to previous / next zone on current screen | Chuyển sang Vùng trước / sau |
| `Win + Alt + Up` | Cycle layout for current screen orientation | Đổi Layout (Ngang hoặc Dọc) |
| `Win + Alt + Enter` | Toggle Maximize / Restore | Phóng to / Khôi phục |
| `Win + Alt + Shift + ← / →` | Move & snap to Left / Right monitor | Chuyển & khớp sang màn hình Trái / Phải |
| `Win + Alt + Down` *(or `PgUp/PgDn`)* | Jump to Next / Prev monitor | Nhảy nhanh sang màn hình kế tiếp / trước |
| `Win + Alt + G` | Raise entire flush Snap Group together | Đưa cả nhóm cửa sổ đang ghép nổi cùng nhau |
| `Win + Alt + S` | Swap with adjacent flush snapped window | Hoán đổi nhanh với cửa sổ ghép cạnh |
| `Win + Alt + T` | Toggle Always-on-Top Pin | Ghim / bỏ ghim cửa sổ luôn nổi trên cùng |
| `Win + Alt + Home` | Restore saved multi-monitor layout | Khôi phục ngay bố cục đa màn hình đã nhớ |
| `Win + Alt + F1` | Show Quick Help, monitors & runtime health | Mở bảng phím tắt, màn hình & trạng thái Hook/DPMS |

---

## Hardened System Integration (`Program Files` + ACL + Manifest Uninstall)

Run **Administrator PowerShell** to install `AeroSnap11` into **`C:\Program Files\AeroSnap11`** with locked DACL (`SYSTEM` + `Administrators` Full Control, `Users` Read+Execute only), SHA-256 verification, rollback on error, and `AtLogon` Scheduled Task (`RunLevel = Highest`, requires an Administrator account to manage elevated apps):
```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\install-system.ps1
```
Manifest-based safe uninstall (deletes ONLY installed files, never user data):
```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\uninstall-system.ps1
```

## Architecture & Known Limits
- Pure `#![no_std]` `#![no_main]` Rust (`/SUBSYSTEM:WINDOWS,6.01`, `/NODEFAULTLIB`), loading optional OS DLLs (`dwmapi.dll`, `wtsapi32.dll`, `shcore.dll`) strictly from `%SystemRoot%\System32\`.
- Static imports are strictly the 5 core Windows 7 DLLs (`KERNEL32.dll`, `USER32.dll`, `GDI32.dll`, `SHELL32.dll`, `ADVAPI32.dll`).
- Background timers run at `80ms` (cursor-idle early exit) for hover splitter and `2500ms` for snapshot capture; snapshots are stored in RAM (up to 64 windows × 8 topologies, cleared on app exit).

```powershell
cargo test --lib
cargo clippy --lib -- -D warnings
cargo clippy --release --bin AeroSnap11 -- -D warnings
cargo build --release --bin AeroSnap11
```

## License
[MIT](LICENSE)
