# Hướng dẫn sử dụng AeroSnap11 (v1.1.0-beta.1)

**AeroSnap11** là tiện ích quản lý đa cửa sổ & đa màn hình lấy cảm hứng từ Windows 11, chạy siêu nhẹ (`~47.5 KiB`, `~2 MB` RAM, `#![no_std]` Rust không phụ thuộc runtime) dành cho **Windows 7 SP1, Windows 8.1, Windows 10 và Windows 11**.

> 🇬🇧 **English User Guide:** [USER-GUIDE.md](USER-GUIDE.md)

---

## 1. Thao tác Chuột

1. **Kéo lên mép trên giữa màn hình (không cần giữ Shift):**
   - Kéo thanh tiêu đề cửa sổ chạm sát mép trên giữa màn hình → lưới vùng tự bung ra.
   - Thả chuột vào vùng `1..4` để khớp; nhấn `Esc` để hủy. *(Vẫn hỗ trợ `Shift + Kéo` ở mọi vị trí.)*
2. **Kéo mép chung resize đồng thời nhiều cửa sổ (H + V — hỗ trợ cả 2 cửa sổ & chữ T 3 cửa sổ):**
   - **Thanh chia nổi (`↔` ngang / `↕` dọc):** Rê chuột vào mép chung đang nhìn thấy giữa các cửa sổ ghép khít → thanh chia nổi (tự scale theo DPI) sẽ hiện lên. Nắm kéo thanh chia để resize đồng thời tất cả cửa sổ cùng mép (kể cả bố cục chữ T 3 cửa sổ) ở thời gian thực ngay cả khi máy tắt `DragFullWindows = 0`, đồng thời tự dừng tại giới hạn nhỏ nhất thật của từng app và **không bao giờ hiện xuyên qua cửa sổ Maximize hoặc game toàn màn hình**.
   - **Kéo trực tiếp viền cửa sổ:** Tự đồng bộ cửa sổ hàng xóm (trực tiếp khi bật `DragFullWindows = 1`, hoặc đồng bộ lúc thả chuột khi `DragFullWindows = 0`; kéo ngược về vị trí cũ hoặc bấm `Esc` sẽ trả hàng xóm về đúng chỗ).
3. **Không tự giãn khi thu nhỏ (No auto-reflow):** Thu nhỏ 1 cửa sổ không làm các cửa sổ còn lại bị thay đổi kích thước.

---

## 2. Ghi nhớ & Khôi phục vị trí đa màn hình

AeroSnap11 lưu trong RAM tối đa **8 tổ hợp màn hình** (tối đa **64 cửa sổ**/snapshot) cộng thêm **1 slot Lưu thủ công riêng** (không bị timer tự động 2,5s ghi đè), và bảo vệ bố cục qua 4 tình huống:
1. **Khóa màn hình (`Win+L`) → Mở khóa** (`WTS_SESSION_LOCK / UNLOCK`).
2. **Màn hình tắt tiết kiệm điện (DPMS) → Bật lại** (`GUID_CONSOLE_DISPLAY_STATE` trên Win8+ & `GUID_MONITOR_POWER_ON` trên Win7 SP1).
3. **Ngủ máy (`Sleep / Hibernate`) → Đánh thức** (`PBT_APMSUSPEND / RESUME`).
4. **Rút cáp màn hình phụ → Cắm lại** (`WM_DISPLAYCHANGE`):
   - Chỉ tự khôi phục khi **khớp chính xác chữ ký tổ hợp màn hình** (không áp nhầm bố cục khi đổi sang dock khác cùng có 2 màn hình).
   - Xác minh đủ `(HWND + PID + thời điểm tạo tiến trình)` để không thao tác nhầm cửa sổ mới khi Windows tái sử dụng handle, và giữ nguyên kích thước `rcNormalPosition` khi khôi phục cửa sổ Maximize.
- Bấm **`Win + Alt + Home`** bất cứ lúc nào để khôi phục ngay (ưu tiên slot Lưu thủ công nếu khớp màn hình hiện tại).

---

## 3. Bảng Phím Tắt

| Phím tắt | Tác dụng |
|---|---|
| `Win + Z` *(hoặc `Win + Alt + Z`)* | Mở **Snap Flyout** trực quan — bấm `1..4` hoặc click chuột (`↑` đổi layout, `Esc` hủy) |
| `Win + Alt + 1 / 2 / 3 / 4` | Khớp cửa sổ đang chọn thẳng vào Vùng 1–4 |
| `Win + Alt + ← / →` | Chuyển cửa sổ sang Vùng trước / sau trên cùng màn hình |
| `Win + Alt + ↑` | Đổi Layout kế tiếp cho đúng hướng (**Ngang** hoặc **Dọc**) của màn hình hiện tại |
| `Win + Alt + Enter` | Phóng to / Khôi phục (Maximize / Restore) |
| `Win + Alt + Shift + ← / →` | Chuyển cửa sổ sang màn hình Trái / Phải & khớp theo hướng Ngang/Dọc của màn đích |
| `Win + Alt + ↓` *(hoặc `PageUp/PageDown`)* | Nhảy nhanh sang màn hình kế tiếp / trước |
| `Win + Alt + G` | **Snap Group Raise:** Đưa cả nhóm cửa sổ đang ghép nổi lên trước cùng nhau |
| `Win + Alt + S` | **Swap:** Hoán đổi nhanh vị trí với cửa sổ đang ghép khít cạnh nhau |
| `Win + Alt + T` | **Always-on-Top:** Ghim / bỏ ghim cửa sổ luôn nổi trên cùng |
| `Win + Alt + Home` | Khôi phục ngay bố cục đa màn hình đã lưu |
| `Win + Alt + F1` | Mở bảng hướng dẫn nhanh, danh sách màn hình & trạng thái Hook/WTS/DPMS |

---

## 4. Cài tích hợp nền hệ thống an toàn (`Program Files` + ACL)

Chạy PowerShell quyền **Administrator** tại thư mục chứa `AeroSnap11.exe`:
```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\install-system.ps1
```
- Cài vào **`C:\Program Files\AeroSnap11\`**, khóa quyền ACL chỉ `SYSTEM` & `Administrators` được ghi (`Users` chỉ Read+Execute), kiểm tra SHA-256, tự rollback nếu lỗi, đăng ký Task Scheduler quyền `Highest` *(tài khoản người dùng cần thuộc nhóm Administrators để quản lý các cửa sổ nâng quyền như AutoCAD / Task Manager)*.
- Gỡ sạch an toàn theo manifest (chỉ xóa đúng file do AeroSnap11 cài, không xóa dữ liệu người dùng):
```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\uninstall-system.ps1
```

## 5. Giới hạn & Trạng thái kiểm thử
- **Đã kiểm thử trực tiếp trên máy thật:** Windows 10 Build 19045 đa màn hình khác DPI (`1920×1080 125%` + `1440×2560 Dọc 100%`, `DragFullWindows = 0`).
- **Windows 7 SP1 / 8.1 / 11:** Đã kiểm định cấu trúc PE (`6.01`, 5 DLL gốc Win7) và API fallback (`GUID_MONITOR_POWER_ON`, `Shcore.dll`), **chưa chạy thử trực tiếp trên máy Windows 7/8.1/11 vật lý**.
- Snapshot lưu trong RAM (mất khi thoát hẳn AeroSnap11); không can thiệp vào nút Maximize hover / Alt+Tab / Task View của Windows Shell.
