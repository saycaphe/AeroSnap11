# AeroSnap11

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Platform](https://img.shields.io/badge/Windows-7%20SP1%20%7C%208.1%20%7C%2010%20%7C%2011-0078D6.svg)](#compatibility)
[![Pure Rust no_std](https://img.shields.io/badge/Pure%20Rust%20no__std-~36%20KiB%20%7C%20~2%20MB%20RAM-orange.svg)](#architecture)

**Bring the full Windows 11 (21H2–24H2) multi-window & multi-monitor experience to Windows 7 SP1, Windows 8.1, Windows 10, and Windows 11** in a single ultra-lightweight **~36 KiB** pure `#![no_std]` Rust executable (`~2 MB` RAM, `0%` idle CPU, zero dependencies).

Bộ máy quản lý **đa cửa sổ & đa màn hình chuẩn Windows 11** chạy siêu nhẹ (`35.5 KiB`, `~2 MB` RAM, `0%` CPU khi nghỉ) cho **Windows 7 SP1, Windows 8.1, Windows 10 và Windows 11** — tải về miễn phí 100% mã nguồn mở.

> 📥 **Free Download / Tải về miễn phí:** [**GitHub Releases (Latest)**](https://github.com/saycaphe/AeroSnap11/releases/latest)
> 📖 **Full User Guides / Hướng dẫn chi tiết:**
> - 🇻🇳 **Tiếng Việt:** [HUONG-DAN-SU-DUNG.md](HUONG-DAN-SU-DUNG.md)
> - 🇬🇧 **English:** [USER-GUIDE.md](USER-GUIDE.md)

---

## 8 Windows 11 Features Included (Win7 SP1 / Win10 / Win11)

1. **0px Multi-Monitor Snap Zones (Landscape + Portrait):** Auto-detects horizontal (`width >= height`, 6 column layouts) and vertical rotated (`height > width`, 6 row/stack layouts) monitors with true `0px` DWM shadow compensation.
2. **Top-Edge Drag Snap Bar (Win11 22H2):** Drag any window title bar up to the top-center strip of any screen to trigger Snap Zones **without holding `Shift`** (`Shift + Drag` also works anywhere).
3. **Interactive Snap Flyout (`Win + Z` / `Win + Alt + Z`):** Opens the interactive visual zone picker — click any zone or press `1..4` (`↑` cycles layout, `Esc` cancels).
4. **Shared-Edge Synchronized Split Resize (H + V, Win11 Snap Groups):** Drag the shared border between 2+ flush snapped windows (side-by-side or stacked top/bottom) and both resize together live at `60 FPS` with `0px` seam!
5. **Multi-Topology Display Memory & Auto-Restore (Win11 21H2):** Remembers up to 4 distinct multi-monitor setups and automatically restores every window across **`Win+L` Lock**, **DPMS Monitor-Off (`GUID_CONSOLE_DISPLAY_STATE`)**, **Sleep/Hibernate**, and **HDMI/DisplayPort/Parsec reconnects** (`Win + Alt + Home` restores anytime).
6. **Minimize Windows on Monitor Disconnect (Win11 21H2):** Optionally minimizes windows belonging to an unplugged external monitor so your laptop screen stays clean, then auto-restores them when reconnected.
7. **Snap Group Raise (`Win + Alt + G`) & Window Swap (`Win + Alt + S`):** Bring an entire flush-snapped window group to the front together, or swap positions with the adjacent window in 1 keypress.
8. **Always-on-Top Pin (`Win + Alt + T`):** Toggle `HWND_TOPMOST` on any window instantly (replaces PowerToys AlwaysOnTop).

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
| `Win + Alt + S` | Swap with adjacent snapped window | Hoán đổi nhanh vị trí 2 cửa sổ liền kề |
| `Win + Alt + T` | Toggle Always-on-Top Pin | Ghim / bỏ ghim cửa sổ luôn nổi trên cùng |
| `Win + Alt + Home` | Restore saved multi-monitor layout | Khôi phục ngay bố cục đa màn hình đã nhớ |
| `Win + Alt + F1` | Show Quick Help & connected monitors | Mở bảng phím tắt & danh sách màn hình |

---

## Native System Integration (Windows 7 SP1 / 10 / 11)

Run **Administrator PowerShell** to install `AeroSnap11` as a silent native `AtLogon` background subsystem (`RunLevel = Highest`, so it snaps & restores even Administrator windows):
```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\install-system.ps1
```
To uninstall cleanly:
```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\uninstall-system.ps1
```

## Architecture & Win7 SP1 Verification
Pure `#![no_std]` `#![no_main]` Rust (`/SUBSYSTEM:WINDOWS,6.01`, `/NODEFAULTLIB`), dynamically loading `dwmapi.dll`, `wtsapi32.dll`, `SetProcessDpiAwarenessContext`, and `RegisterPowerSettingNotification` at runtime. Static imports are strictly the 5 core Windows 7 DLLs (`KERNEL32.dll`, `USER32.dll`, `GDI32.dll`, `SHELL32.dll`, `ADVAPI32.dll`).

```powershell
cargo test --lib
cargo build --release --bin AeroSnap11
```

## License
[MIT](LICENSE)
