# Hướng dẫn sử dụng AeroSnap11 (v1.0.0)

**AeroSnap11** mang trọn bộ **8 tính năng đa cửa sổ & đa màn hình chuẩn Windows 11** xuống chạy mượt trên **Windows 7 SP1, Windows 8.1, Windows 10 và Windows 11** trong duy nhất 1 file `.exe` **`~35.5 KiB`** (`~2 MB` RAM, `0%` CPU khi nghỉ).

> 🇬🇧 **English User Guide:** [USER-GUIDE.md](USER-GUIDE.md)

---

## 1. Thao tác Chuột (Y hệt Windows 11)

1. **Kéo lên mép trên giữa màn hình (Win11 22H2 — không cần giữ Shift):**
   - Kéo thanh tiêu đề bất kỳ cửa sổ nào chạm sát mép trên giữa màn hình → lưới vùng tự động bung ra.
   - Thả chuột vào vùng `1..4` để khớp `0px`. Nhấn `Esc` nếu muốn hủy.
   - *(Vẫn hỗ trợ giữ `Shift + Kéo` ở bất kỳ vị trí nào trên màn hình như PowerToys FancyZones.)*
2. **Kéo mép chung resize đồng thời cả 2 cửa sổ (Win11 Split Resize — Ngang & Dọc):**
   - Khi 2 (hoặc 4) cửa sổ đã nằm khít cạnh nhau (chia cột trên màn Ngang hoặc chia hàng trên màn Dọc), chỉ cần đưa chuột vào **mép chung giữa 2 cửa sổ** và kéo → **cả 2 cửa sổ tự co giãn đồng thời** mượt mà ở 60 FPS, giữ nguyên khe hở `0px`.
3. **Không tự giãn khi thu nhỏ (No auto-reflow):** Thu nhỏ 1 cửa sổ trong nhóm 3 cửa sổ không làm 2 cửa sổ còn lại bị nhảy kích thước.

---

## 2. Tự động ghi nhớ & khôi phục vị trí đa màn hình (Win11 21H2 cho Windows 7 / 10)

AeroSnap11 lưu độc lập tới **4 tổ hợp màn hình khác nhau** (ví dụ: bàn làm việc 2 màn hình Ngang+Dọc, 3 màn hình...) và tự bảo vệ + khôi phục cửa sổ trong **cả 4 tình huống**:
1. **Khóa màn hình (`Win+L`) → Mở khóa** (`WTS_SESSION_LOCK / UNLOCK`).
2. **Màn hình tự tắt tiết kiệm điện (DPMS) → Lắc chuột bật lại** (`GUID_CONSOLE_DISPLAY_STATE`).
3. **Ngủ máy (`Sleep / Hibernate`) → Đánh thức** (`PBT_APMSUSPEND / RESUME`).
4. **Rút cáp màn hình ngoài / Dock → Cắm lại** (`WM_DISPLAYCHANGE`):
   - Khi bật tùy chọn **Tự thu nhỏ cửa sổ màn hình phụ khi rút cáp**, các cửa sổ ở màn hình vừa rút sẽ tự thu nhỏ xuống Taskbar để màn hình Laptop luôn gọn, và **tự bung về đúng vị trí** ngay khi cắm lại màn hình ngoài!
- Cần khôi phục thủ công ngay lập tức: bấm **`Win + Alt + Home`**.

---

## 3. Bảng Phím Tắt Đầy Đủ

| Phím tắt | Tác dụng |
|---|---|
| `Win + Z` *(hoặc `Win + Alt + Z`)* | Mở **Snap Flyout** trực quan — bấm `1..4` hoặc click chuột để snap (`↑` đổi layout, `Esc` hủy) |
| `Win + Alt + 1 / 2 / 3 / 4` | Khớp cửa sổ đang chọn thẳng vào Vùng 1–4 |
| `Win + Alt + ← / →` | Chuyển cửa sổ sang Vùng trước / sau trên cùng màn hình |
| `Win + Alt + ↑` | Đổi sang Layout kế tiếp cho đúng chiều (**Ngang** hoặc **Dọc**) của màn hình hiện tại |
| `Win + Alt + Enter` | Phóng to / Khôi phục (Maximize / Restore) |
| `Win + Alt + Shift + ← / →` | Chuyển cửa sổ sang màn hình Trái / Phải & khớp theo hướng Ngang/Dọc của màn đích |
| `Win + Alt + ↓` *(hoặc `PageUp/PageDown`)* | Nhảy nhanh sang màn hình kế tiếp / trước |
| `Win + Alt + G` | **Snap Group Raise:** Đưa cả nhóm cửa sổ đang ghép nổi lên trước cùng nhau |
| `Win + Alt + S` | **Swap:** Hoán đổi nhanh vị trí cửa sổ đang chọn với cửa sổ liền kề |
| `Win + Alt + T` | **Always-on-Top:** Ghim / bỏ ghim cửa sổ luôn nổi trên mọi cửa sổ khác |
| `Win + Alt + Home` | Khôi phục ngay bố cục đa màn hình đã lưu |
| `Win + Alt + F1` | Mở bảng hướng dẫn nhanh & danh sách màn hình đang kết nối |

---

## 4. Cài tích hợp nền hệ thống (Khuyên dùng cho Windows 7 / 10 / 11)

Chạy PowerShell quyền **Administrator** tại thư mục chứa `AeroSnap11.exe`:
```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\install-system.ps1
```
Cài vào `C:\ProgramData\AeroSnap11\`, tự chạy ngầm qua Task Scheduler quyền **Highest** (để snap & khôi phục được cả cửa sổ Administrator như Task Manager, Admin CMD, CAD). Muốn gỡ bỏ sạch chỉ cần chạy `uninstall-system.ps1`.
