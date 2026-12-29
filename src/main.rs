#![no_std]
#![no_main]
#![windows_subsystem = "windows"]
#![allow(
    clippy::upper_case_acronyms,
    clippy::missing_safety_doc,
    clippy::manual_c_str_literals,
    clippy::missing_transmute_annotations
)]

use aerosnap11_engine::{
    clamp_compensated_for_adjacent_monitors, clamp_zone_index, compute_compensated_rect,
    compute_oriented_zones, compute_seam_member_rect, compute_synced_neighbor_rect,
    detect_seam_at_cursor, detect_shared_edge, find_nearest_zone_index, find_snap_group_members,
    find_zone_at_point, is_top_edge_snap_trigger, oriented_layout_label, rect_visible_on_monitors,
    scale_by_dpi, should_capture_snapshot, window_needs_restore, ActiveSeam, LayoutKind,
    LinkedNeighbor, LinkedNeighborList, MonitorEntry, MonitorList, Orientation,
    PortraitLayoutKind, Rect, SavedWindow, SeamAxis, TopologyBank, WindowBox, WindowSnapshot,
    ZoneList, MAX_GROUP_WINDOWS,
};
use core::ffi::c_void;
use core::mem::{size_of, zeroed};
use core::panic::PanicInfo;
use core::ptr::{null, null_mut};

// Required CRT symbols when linking with /NODEFAULTLIB (zero VCRUNTIME140 / UCRT / Win8+ static APIs)
#[no_mangle]
pub static _fltused: i32 = 0;

#[no_mangle]
pub unsafe extern "C" fn memcpy(dest: *mut c_void, src: *const c_void, n: usize) -> *mut c_void {
    let d = dest as *mut u8;
    let s = src as *const u8;
    let mut i = 0;
    while i < n {
        *d.add(i) = *s.add(i);
        i += 1;
    }
    dest
}

#[no_mangle]
pub unsafe extern "C" fn memmove(dest: *mut c_void, src: *const c_void, n: usize) -> *mut c_void {
    let d = dest as *mut u8;
    let s = src as *const u8;
    if (d as usize) < (s as usize) {
        let mut i = 0;
        while i < n {
            *d.add(i) = *s.add(i);
            i += 1;
        }
    } else {
        let mut i = n;
        while i > 0 {
            i -= 1;
            *d.add(i) = *s.add(i);
        }
    }
    dest
}

#[no_mangle]
pub unsafe extern "C" fn memset(s: *mut c_void, c: i32, n: usize) -> *mut c_void {
    let p = s as *mut u8;
    let mut i = 0;
    while i < n {
        *p.add(i) = c as u8;
        i += 1;
    }
    s
}

#[no_mangle]
pub unsafe extern "C" fn memcmp(s1: *const c_void, s2: *const c_void, n: usize) -> i32 {
    let p1 = s1 as *const u8;
    let p2 = s2 as *const u8;
    let mut i = 0;
    while i < n {
        let a = *p1.add(i);
        let b = *p2.add(i);
        if a != b {
            return (a as i32) - (b as i32);
        }
        i += 1;
    }
    0
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    unsafe { ExitProcess(1) }
}

type BOOL = i32;
type DWORD = u32;
type UINT = u32;
type WORD = u16;
type LONG = i32;
type LPARAM = isize;
type WPARAM = usize;
type LRESULT = isize;
type HWND = *mut c_void;
type HINSTANCE = *mut c_void;
type HMODULE = *mut c_void;
type HICON = *mut c_void;
type HCURSOR = *mut c_void;
type HBRUSH = *mut c_void;
type HPEN = *mut c_void;
type HFONT = *mut c_void;
type HDC = *mut c_void;
type HMENU = *mut c_void;
type HBITMAP = *mut c_void;
type HGDIOBJ = *mut c_void;
type HMONITOR = *mut c_void;
type HWINEVENTHOOK = *mut c_void;
type HANDLE = *mut c_void;
type HKEY = *mut c_void;

#[repr(C)]
#[derive(Copy, Clone, Default)]
struct POINT {
    x: LONG,
    y: LONG,
}

#[repr(C)]
struct MSG {
    hwnd: HWND,
    message: UINT,
    wparam: WPARAM,
    lparam: LPARAM,
    time: DWORD,
    pt: POINT,
}

#[repr(C)]
struct WNDCLASSEXW {
    cb_size: UINT,
    style: UINT,
    lpfn_wnd_proc: Option<unsafe extern "system" fn(HWND, UINT, WPARAM, LPARAM) -> LRESULT>,
    cb_cls_extra: i32,
    cb_wnd_extra: i32,
    h_instance: HINSTANCE,
    h_icon: HICON,
    h_cursor: HCURSOR,
    hbr_background: HBRUSH,
    lpsz_menu_name: *const u16,
    lpsz_class_name: *const u16,
    h_icon_sm: HICON,
}

#[repr(C)]
struct PAINTSTRUCT {
    hdc: HDC,
    f_erase: BOOL,
    rc_paint: Rect,
    f_restore: BOOL,
    f_inc_update: BOOL,
    rgb_reserved: [u8; 32],
}

#[repr(C)]
struct MONITORINFO {
    cb_size: DWORD,
    rc_monitor: Rect,
    rc_work: Rect,
    dw_flags: DWORD,
}

#[repr(C)]
struct NOTIFYICONDATAW {
    cb_size: DWORD,
    hwnd: HWND,
    u_id: UINT,
    u_flags: UINT,
    u_callback_message: UINT,
    h_icon: HICON,
    sz_tip: [u16; 128],
    dw_state: DWORD,
    dw_state_mask: DWORD,
    sz_info: [u16; 256],
    u_timeout_or_version: UINT,
    sz_info_title: [u16; 64],
    dw_info_flags: DWORD,
    guid_item: [u8; 16],
    h_balloon_icon: HICON,
}

#[repr(C)]
struct ICONINFO {
    f_icon: BOOL,
    x_hotspot: DWORD,
    y_hotspot: DWORD,
    hbm_mask: HBITMAP,
    hbm_color: HBITMAP,
}

#[repr(C)]
struct BITMAPINFOHEADER {
    bi_size: DWORD,
    bi_width: LONG,
    bi_height: LONG,
    bi_planes: WORD,
    bi_bit_count: WORD,
    bi_compression: DWORD,
    bi_size_image: DWORD,
    bi_x_pels_per_meter: LONG,
    bi_y_pels_per_meter: LONG,
    bi_clr_used: DWORD,
    bi_clr_important: DWORD,
}

#[repr(C)]
struct BITMAPINFO {
    bmi_header: BITMAPINFOHEADER,
    bmi_colors: [DWORD; 1],
}

#[repr(C)]
#[derive(Copy, Clone, PartialEq, Eq)]
struct GUID {
    data1: u32,
    data2: u16,
    data3: u16,
    data4: [u8; 8],
}

#[repr(C)]
struct POWERBROADCAST_SETTING {
    power_setting: GUID,
    data_length: DWORD,
    data: [u8; 4],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
struct FILETIME {
    dw_low_date_time: DWORD,
    dw_high_date_time: DWORD,
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
struct WINDOWPLACEMENT {
    length: UINT,
    flags: UINT,
    show_cmd: UINT,
    pt_min_position: POINT,
    pt_max_position: POINT,
    rc_normal_position: Rect,
}

// Compile-time ABI layout verification for critical Win32 x64 structs
const _: () = {
    assert!(size_of::<WNDCLASSEXW>() == 80);
    assert!(size_of::<MONITORINFO>() == 40);
    assert!(size_of::<WINDOWPLACEMENT>() == 44);
    assert!(size_of::<FILETIME>() == 8);
};

// GUID_CONSOLE_DISPLAY_STATE (Win8+): {6FE69556-704A-47A0-8F24-C28D936FDA47}
const GUID_CONSOLE_DISPLAY_STATE: GUID = GUID {
    data1: 0x6FE6_9556,
    data2: 0x704A,
    data3: 0x47A0,
    data4: [0x8F, 0x24, 0xC2, 0x8D, 0x93, 0x6F, 0xDA, 0x47],
};

// GUID_MONITOR_POWER_ON (Windows 7 SP1+): {02731015-4510-4526-99E6-E5A17EBD1AEA}
const GUID_MONITOR_POWER_ON: GUID = GUID {
    data1: 0x0273_1015,
    data2: 0x4510,
    data3: 0x4526,
    data4: [0x99, 0xE6, 0xE5, 0xA1, 0x7E, 0xBD, 0x1A, 0xEA],
};

const WM_NULL: UINT = 0x0000;
const WM_DESTROY: UINT = 0x0002;
const WM_ACTIVATE: UINT = 0x0006;
const WM_PAINT: UINT = 0x000F;
const WM_SETCURSOR: UINT = 0x0020;
const WM_DISPLAYCHANGE: UINT = 0x007E;
const WM_KEYDOWN: UINT = 0x0100;
const WM_COMMAND: UINT = 0x0111;
const WM_TIMER: UINT = 0x0113;
const WM_MOUSEMOVE: UINT = 0x0200;
const WM_LBUTTONDOWN: UINT = 0x0201;
const WM_LBUTTONUP: UINT = 0x0202;
const WM_RBUTTONUP: UINT = 0x0205;
const WM_CAPTURECHANGED: UINT = 0x0215;
const WM_POWERBROADCAST: UINT = 0x0218;
const IDC_SIZEWE: usize = 32644;
const IDC_SIZENS: usize = 32645;
const WM_WTSSESSION_CHANGE: UINT = 0x02B1;
const WM_HOTKEY: UINT = 0x0312;
const WM_TRAYICON: UINT = 0x8001;

const WTS_SESSION_LOCK: WPARAM = 0x7;
const WTS_SESSION_UNLOCK: WPARAM = 0x8;
const NOTIFY_FOR_THIS_SESSION: DWORD = 0;
const PBT_APMSUSPEND: WPARAM = 0x0004;
const PBT_APMRESUMESUSPEND: WPARAM = 0x0007;
const PBT_APMRESUMEAUTOMATIC: WPARAM = 0x0012;
const PBT_POWERSETTINGCHANGE: WPARAM = 0x8013;
const DEVICE_NOTIFY_WINDOW_HANDLE: DWORD = 0;

const WS_POPUP: DWORD = 0x8000_0000;
const WS_CAPTION: DWORD = 0x00C0_0000;
const WS_THICKFRAME: DWORD = 0x0004_0000;
const WS_EX_LAYERED: DWORD = 0x0008_0000;
const WS_EX_TRANSPARENT: DWORD = 0x0000_0020;
const WS_EX_TOPMOST: DWORD = 0x0000_0008;
const WS_EX_TOOLWINDOW: DWORD = 0x0000_0080;
const WS_EX_NOACTIVATE: DWORD = 0x0800_0000;
const WS_CHILD: DWORD = 0x4000_0000;

const SW_HIDE: i32 = 0;
const SW_SHOWNORMAL: i32 = 1;
const SW_MAXIMIZE: i32 = 3;
const SW_SHOWMAXIMIZED: UINT = 3;
const SW_SHOWNOACTIVATE: i32 = 4;
const SW_SHOW: i32 = 5;
const SW_MINIMIZE: i32 = 6;
const SW_RESTORE: i32 = 9;

const GW_OWNER: UINT = 4;
const PROCESS_QUERY_LIMITED_INFORMATION: DWORD = 0x1000;
const DWMWA_EXTENDED_FRAME_BOUNDS: DWORD = 9;
const DWMWA_CLOAKED: DWORD = 14;

const HWND_TOP: HWND = 0isize as HWND;
const HWND_TOPMOST: HWND = -1isize as HWND;
const HWND_NOTOPMOST: HWND = -2isize as HWND;
const SWP_NOSIZE: UINT = 0x0001;
const SWP_NOMOVE: UINT = 0x0002;
const SWP_NOZORDER: UINT = 0x0004;
const SWP_NOACTIVATE: UINT = 0x0010;
const SWP_FRAMECHANGED: UINT = 0x0020;
const SWP_SHOWWINDOW: UINT = 0x0040;

const LWA_ALPHA: DWORD = 0x02;
const MONITOR_DEFAULTTONEAREST: DWORD = 2;
const MONITORINFOF_PRIMARY: DWORD = 1;
const INVALID_FILE_ATTRIBUTES: DWORD = 0xFFFF_FFFF;

const EVENT_SYSTEM_MOVESIZESTART: DWORD = 0x000A;
const EVENT_SYSTEM_MOVESIZEEND: DWORD = 0x000B;
const WINEVENT_OUTOFCONTEXT: DWORD = 0x0000;
const WINEVENT_SKIPOWNPROCESS: DWORD = 0x0002;

const VK_LBUTTON: i32 = 0x01;
const VK_SHIFT: i32 = 0x10;
const VK_ESCAPE: i32 = 0x1B;
const VK_RETURN: UINT = 0x0D;
const VK_PRIOR: UINT = 0x21;
const VK_NEXT: UINT = 0x22;
const VK_HOME: UINT = 0x24;
const VK_LEFT: UINT = 0x25;
const VK_UP: UINT = 0x26;
const VK_RIGHT: UINT = 0x27;
const VK_DOWN: UINT = 0x28;
const VK_1: UINT = 0x31;
const VK_2: UINT = 0x32;
const VK_3: UINT = 0x33;
const VK_4: UINT = 0x34;
const VK_G: UINT = 0x47;
const VK_S: UINT = 0x53;
const VK_T: UINT = 0x54;
const VK_Z: UINT = 0x5A;
const VK_F1: UINT = 0x70;

const MOD_ALT: UINT = 0x0001;
const MOD_SHIFT: UINT = 0x0004;
const MOD_WIN: UINT = 0x0008;
const MOD_NOREPEAT: UINT = 0x4000;

const HK_ZONE_1: i32 = 101;
const HK_ZONE_2: i32 = 102;
const HK_ZONE_3: i32 = 103;
const HK_ZONE_4: i32 = 104;
const HK_PREV_ZONE: i32 = 105;
const HK_NEXT_ZONE: i32 = 106;
const HK_CYCLE_LAYOUT: i32 = 107;
const HK_MAXIMIZE: i32 = 108;
const HK_PREV_MON: i32 = 109;
const HK_NEXT_MON: i32 = 110;
const HK_PREV_MON_PGUP: i32 = 111;
const HK_NEXT_MON_PGDN: i32 = 112;
const HK_NEXT_MON_DOWN: i32 = 113;
const HK_HELP: i32 = 114;
const HK_RESTORE_LAYOUT: i32 = 115;
const HK_FLYOUT_WIN_Z: i32 = 116;
const HK_FLYOUT_ALT_Z: i32 = 117;
const HK_GROUP_RAISE: i32 = 118;
const HK_SWAP_WINDOW: i32 = 119;
const HK_PIN_TOPMOST: i32 = 120;

const TIMER_DRAG_POLL: usize = 1;
const TIMER_FLASH_HIDE: usize = 2;
const TIMER_SNAPSHOT_POLL: usize = 3;
const TIMER_RESTORE_CHECK: usize = 4;
const TIMER_SEAM_HOVER: usize = 5;

const NIF_MESSAGE: UINT = 0x0000_0001;
const NIF_ICON: UINT = 0x0000_0002;
const NIF_TIP: UINT = 0x0000_0004;
const NIM_ADD: DWORD = 0x0000_0000;
const NIM_MODIFY: DWORD = 0x0000_0001;
const NIM_DELETE: DWORD = 0x0000_0002;

const MF_STRING: UINT = 0x0000_0000;
const MF_GRAYED: UINT = 0x0000_0001;
const MF_CHECKED: UINT = 0x0000_0008;
const MF_POPUP: UINT = 0x0000_0010;
const MF_SEPARATOR: UINT = 0x0000_0800;
const TPM_RIGHTBUTTON: UINT = 0x0002;

const MB_OK: UINT = 0x0000_0000;
const MB_ICONINFORMATION: UINT = 0x0000_0040;
const MB_SETFOREGROUND: UINT = 0x0001_0000;

const IDM_LAND_BASE: usize = 2000;
const IDM_PORT_BASE: usize = 2020;
const IDM_OPEN_GUIDE_VI: usize = 2090;
const IDM_OPEN_GUIDE_EN: usize = 2091;
const IDM_QUICK_HELP: usize = 2092;
const IDM_TOP_EDGE: usize = 2093;
const IDM_SPLIT_RESIZE: usize = 2094;
const IDM_AUTO_RESTORE: usize = 2095;
const IDM_MIN_ON_UNPLUG: usize = 2096;
const IDM_RESTORE_NOW: usize = 2097;
const IDM_SAVE_NOW: usize = 2098;
const IDM_AUTOSTART: usize = 2100;
const IDM_EXIT: usize = 2199;

const GWL_STYLE: i32 = -16;
const GWL_EXSTYLE: i32 = -20;
const GA_ROOT: UINT = 2;
const ERROR_ALREADY_EXISTS: DWORD = 183;

const TRANSPARENT_BK: i32 = 1;
const DT_CENTER: UINT = 0x01;
const DT_VCENTER: UINT = 0x04;
const DT_SINGLELINE: UINT = 0x20;
const DT_END_ELLIPSIS: UINT = 0x8000;
const PS_SOLID: i32 = 0;

// Sign-extended x64 HKEY_CURRENT_USER matching Windows SDK winreg.h: ((HKEY)(ULONG_PTR)((LONG)0x80000001))
const HKEY_CURRENT_USER: HKEY = (-2_147_483_647isize) as HKEY;
const KEY_READ: DWORD = 0x20019;
const KEY_WRITE: DWORD = 0x20006;
const REG_SZ: DWORD = 1;
const REG_DWORD: DWORD = 4;

const DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2: isize = -4;
const PROCESS_PER_MONITOR_DPI_AWARE: i32 = 2;
const MDT_EFFECTIVE_DPI: i32 = 0;

// Strictly Windows 7 SP1+ core system DLL imports ONLY (zero UCRT / VCRUNTIME / Win8+ static APIs)
#[link(name = "kernel32")]
extern "system" {
    fn ExitProcess(u_exit_code: UINT) -> !;
    fn GetModuleHandleW(lp_module_name: *const u16) -> HINSTANCE;
    fn LoadLibraryW(lp_lib_file_name: *const u16) -> HMODULE;
    fn GetSystemDirectoryW(lp_buffer: *mut u16, u_size: UINT) -> UINT;
    fn GetProcAddress(h_module: HMODULE, lp_proc_name: *const u8) -> *const c_void;
    fn CreateMutexW(lp_mutex_attributes: *const c_void, b_initial_owner: BOOL, lp_name: *const u16) -> HANDLE;
    fn GetLastError() -> DWORD;
    fn GetModuleFileNameW(h_module: HINSTANCE, lp_filename: *mut u16, n_size: DWORD) -> DWORD;
    fn GetFileAttributesW(lp_file_name: *const u16) -> DWORD;
    fn OpenProcess(dw_desired_access: DWORD, b_inherit_handle: BOOL, dw_process_id: DWORD) -> HANDLE;
    fn GetProcessTimes(
        h_process: HANDLE,
        lp_creation_time: *mut FILETIME,
        lp_exit_time: *mut FILETIME,
        lp_kernel_time: *mut FILETIME,
        lp_user_time: *mut FILETIME,
    ) -> BOOL;
    fn CloseHandle(h_object: HANDLE) -> BOOL;
}

#[link(name = "user32")]
extern "system" {
    fn RegisterClassExW(lpwcx: *const WNDCLASSEXW) -> WORD;
    fn RegisterWindowMessageW(lp_string: *const u16) -> UINT;
    fn CreateWindowExW(
        dw_ex_style: DWORD, lp_class_name: *const u16, lp_window_name: *const u16, dw_style: DWORD,
        x: i32, y: i32, n_width: i32, n_height: i32,
        h_wnd_parent: HWND, h_menu: HMENU, h_instance: HINSTANCE, lp_param: *mut c_void,
    ) -> HWND;
    fn DefWindowProcW(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT;
    fn GetMessageW(lp_msg: *mut MSG, hwnd: HWND, min: UINT, max: UINT) -> BOOL;
    fn TranslateMessage(lp_msg: *const MSG) -> BOOL;
    fn DispatchMessageW(lp_msg: *const MSG) -> LRESULT;
    fn PostMessageW(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> BOOL;
    fn PostQuitMessage(exit_code: i32);
    fn DestroyWindow(hwnd: HWND) -> BOOL;
    fn ShowWindow(hwnd: HWND, cmd_show: i32) -> BOOL;
    fn SetLayeredWindowAttributes(hwnd: HWND, cr_key: DWORD, b_alpha: u8, dw_flags: DWORD) -> BOOL;
    fn SetWindowPos(hwnd: HWND, insert_after: HWND, x: i32, y: i32, cx: i32, cy: i32, flags: UINT) -> BOOL;
    fn InvalidateRect(hwnd: HWND, lp_rect: *const Rect, b_erase: BOOL) -> BOOL;
    fn UpdateWindow(hwnd: HWND) -> BOOL;
    fn BeginPaint(hwnd: HWND, lp_paint: *mut PAINTSTRUCT) -> HDC;
    fn EndPaint(hwnd: HWND, lp_paint: *const PAINTSTRUCT) -> BOOL;
    fn FillRect(hdc: HDC, lprc: *const Rect, hbr: HBRUSH) -> i32;
    fn DrawTextW(hdc: HDC, lpch_text: *const u16, cch_text: i32, lprc: *mut Rect, format: UINT) -> i32;
    fn SetTimer(hwnd: HWND, n_id_event: usize, u_elapse: UINT, lp_timer_func: *const c_void) -> usize;
    fn KillTimer(hwnd: HWND, u_id_event: usize) -> BOOL;
    fn GetCursorPos(lp_point: *mut POINT) -> BOOL;
    fn GetAsyncKeyState(v_key: i32) -> i16;
    fn MonitorFromPoint(pt: POINT, dw_flags: DWORD) -> HMONITOR;
    fn MonitorFromWindow(hwnd: HWND, dw_flags: DWORD) -> HMONITOR;
    fn GetMonitorInfoW(h_monitor: HMONITOR, lpmi: *mut MONITORINFO) -> BOOL;
    fn EnumDisplayMonitors(
        hdc: HDC,
        lprc_clip: *const Rect,
        lpfn_enum: unsafe extern "system" fn(HMONITOR, HDC, *mut Rect, LPARAM) -> BOOL,
        dw_data: LPARAM,
    ) -> BOOL;
    fn EnumWindows(lp_enum_func: unsafe extern "system" fn(HWND, LPARAM) -> BOOL, lparam: LPARAM) -> BOOL;
    fn GetWindowRect(hwnd: HWND, lp_rect: *mut Rect) -> BOOL;
    fn GetClassNameW(hwnd: HWND, lp_class_name: *mut u16, n_max_count: i32) -> i32;
    fn IsZoomed(hwnd: HWND) -> BOOL;
    fn IsIconic(hwnd: HWND) -> BOOL;
    fn IsWindow(hwnd: HWND) -> BOOL;
    fn IsWindowVisible(hwnd: HWND) -> BOOL;
    fn IsHungAppWindow(hwnd: HWND) -> BOOL;
    fn GetWindow(hwnd: HWND, u_cmd: UINT) -> HWND;
    fn GetWindowThreadProcessId(hwnd: HWND, lpdw_process_id: *mut DWORD) -> DWORD;
    fn GetWindowPlacement(hwnd: HWND, lpwndpl: *mut WINDOWPLACEMENT) -> BOOL;
    fn SetWindowPlacement(hwnd: HWND, lpwndpl: *const WINDOWPLACEMENT) -> BOOL;
    fn GetWindowLongW(hwnd: HWND, n_index: i32) -> LONG;
    fn SetWindowLongW(hwnd: HWND, n_index: i32, dw_new_long: LONG) -> LONG;
    fn GetAncestor(hwnd: HWND, ga_flags: UINT) -> HWND;
    fn GetForegroundWindow() -> HWND;
    fn SetForegroundWindow(hwnd: HWND) -> BOOL;
    fn RegisterHotKey(hwnd: HWND, id: i32, fs_modifiers: UINT, vk: UINT) -> BOOL;
    fn UnregisterHotKey(hwnd: HWND, id: i32) -> BOOL;
    fn SetWinEventHook(
        event_min: DWORD, event_max: DWORD, hmod_win_event_proc: HINSTANCE,
        pfn_win_event_proc: unsafe extern "system" fn(HWINEVENTHOOK, DWORD, HWND, LONG, LONG, DWORD, DWORD),
        id_process: DWORD, id_thread: DWORD, dw_flags: DWORD,
    ) -> HWINEVENTHOOK;
    fn UnhookWinEvent(h_win_event_hook: HWINEVENTHOOK) -> BOOL;
    fn CreatePopupMenu() -> HMENU;
    fn AppendMenuW(h_menu: HMENU, u_flags: UINT, u_id_new_item: usize, lp_new_item: *const u16) -> BOOL;
    fn TrackPopupMenu(h_menu: HMENU, u_flags: UINT, x: i32, y: i32, n_reserved: i32, hwnd: HWND, prc_rect: *const Rect) -> BOOL;
    fn DestroyMenu(h_menu: HMENU) -> BOOL;
    fn CreateIconIndirect(piconinfo: *const ICONINFO) -> HICON;
    fn DestroyIcon(h_icon: HICON) -> BOOL;
    fn LoadCursorW(h_instance: HINSTANCE, lp_cursor_name: *const u16) -> HCURSOR;
    fn SetCursor(h_cursor: HCURSOR) -> HCURSOR;
    fn SetCapture(hwnd: HWND) -> HWND;
    fn ReleaseCapture() -> BOOL;
    fn MessageBoxW(hwnd: HWND, lp_text: *const u16, lp_caption: *const u16, u_type: UINT) -> i32;
    fn SetProcessDPIAware() -> BOOL;
}

#[link(name = "gdi32")]
extern "system" {
    fn CreateSolidBrush(color: DWORD) -> HBRUSH;
    fn CreatePen(style: i32, width: i32, color: DWORD) -> HPEN;
    fn CreateFontW(
        height: i32, width: i32, escapement: i32, orientation: i32, weight: i32,
        italic: DWORD, underline: DWORD, strikeout: DWORD, charset: DWORD,
        out_precision: DWORD, clip_precision: DWORD, quality: DWORD,
        pitch_and_family: DWORD, face_name: *const u16,
    ) -> HFONT;
    fn SelectObject(hdc: HDC, h: HGDIOBJ) -> HGDIOBJ;
    fn DeleteObject(ho: HGDIOBJ) -> BOOL;
    fn SetBkMode(hdc: HDC, mode: i32) -> i32;
    fn SetTextColor(hdc: HDC, color: DWORD) -> DWORD;
    fn Rectangle(hdc: HDC, left: i32, top: i32, right: i32, bottom: i32) -> BOOL;
    fn CreateDIBSection(hdc: HDC, lpbmi: *const BITMAPINFO, usage: UINT, ppv_bits: *mut *mut c_void, h_section: HANDLE, offset: DWORD) -> HBITMAP;
    fn CreateBitmap(n_width: i32, n_height: i32, n_planes: UINT, n_bit_count: UINT, lp_bits: *const c_void) -> HBITMAP;
}

#[link(name = "shell32")]
extern "system" {
    fn Shell_NotifyIconW(dw_message: DWORD, lp_data: *mut NOTIFYICONDATAW) -> BOOL;
    fn ShellExecuteW(
        hwnd: HWND, lp_operation: *const u16, lp_file: *const u16,
        lp_parameters: *const u16, lp_directory: *const u16, n_show_cmd: i32,
    ) -> HINSTANCE;
}

#[link(name = "advapi32")]
extern "system" {
    fn RegCreateKeyExW(
        h_key: HKEY, lp_sub_key: *const u16, reserved: DWORD, lp_class: *const u16,
        dw_options: DWORD, sam_desired: DWORD, lp_security_attributes: *const c_void,
        phk_result: *mut HKEY, lpdw_disposition: *mut DWORD,
    ) -> LONG;
    fn RegOpenKeyExW(h_key: HKEY, lp_sub_key: *const u16, ul_options: DWORD, sam_desired: DWORD, phk_result: *mut HKEY) -> LONG;
    fn RegQueryValueExW(h_key: HKEY, lp_value_name: *const u16, lp_reserved: *mut DWORD, lp_type: *mut DWORD, lp_data: *mut u8, lpcb_data: *mut DWORD) -> LONG;
    fn RegSetValueExW(h_key: HKEY, lp_value_name: *const u16, reserved: DWORD, dw_type: DWORD, lp_data: *const u8, cb_data: DWORD) -> LONG;
    fn RegDeleteValueW(h_key: HKEY, lp_value_name: *const u16) -> LONG;
    fn RegCloseKey(h_key: HKEY) -> LONG;
}

type DwmGetWindowAttributeFn = unsafe extern "system" fn(HWND, DWORD, *mut c_void, DWORD) -> LONG;
type WtsRegisterFn = unsafe extern "system" fn(HWND, DWORD) -> BOOL;
type WtsUnregisterFn = unsafe extern "system" fn(HWND) -> BOOL;
type RegPowerNotifyFn = unsafe extern "system" fn(HWND, *const GUID, DWORD) -> HANDLE;
type UnregPowerNotifyFn = unsafe extern "system" fn(HANDLE) -> BOOL;
type SetProcessDpiAwarenessFn = unsafe extern "system" fn(i32) -> LONG;
type GetDpiForMonitorFn = unsafe extern "system" fn(HMONITOR, i32, *mut UINT, *mut UINT) -> LONG;

struct WideBuf<const N: usize> {
    data: [u16; N],
    len: usize,
}

impl<const N: usize> WideBuf<N> {
    const fn new() -> Self {
        Self { data: [0; N], len: 0 }
    }
    fn clear(&mut self) {
        self.len = 0;
        if N > 0 { self.data[0] = 0; }
    }
    fn push_u16(&mut self, ch: u16) {
        if N > 0 && self.len + 1 < N {
            self.data[self.len] = ch;
            self.len += 1;
            self.data[self.len] = 0;
        }
    }
    fn push_str(&mut self, s: &str) {
        for u in s.encode_utf16() {
            if N == 0 || self.len + 1 >= N { break; }
            self.data[self.len] = u;
            self.len += 1;
        }
        if N > 0 { self.data[self.len] = 0; }
    }
    fn push_usize(&mut self, mut v: usize) {
        let mut digits = [0u16; 20];
        let mut count = 0usize;
        if v == 0 {
            self.push_u16(b'0' as u16);
            return;
        }
        while v > 0 && count < digits.len() {
            digits[count] = (b'0' + (v % 10) as u8) as u16;
            v /= 10;
            count += 1;
        }
        while count > 0 {
            count -= 1;
            self.push_u16(digits[count]);
        }
    }
    fn push_i32(&mut self, v: i32) {
        if v < 0 {
            self.push_u16(b'-' as u16);
            self.push_usize(v.wrapping_neg() as u32 as usize);
        } else {
            self.push_usize(v as usize);
        }
    }
    fn as_ptr(&self) -> *const u16 {
        self.data.as_ptr()
    }
    fn len(&self) -> usize {
        self.len
    }
}

struct AppState {
    host_hwnd: HWND,
    overlay_hwnd: HWND,
    splitter_hwnd: HWND,
    tray_icon: HICON,
    wm_taskbar_created: UINT,
    dwm_get_attr: Option<DwmGetWindowAttributeFn>,
    landscape_layout: LayoutKind,
    portrait_layout: PortraitLayoutKind,
    dragging_hwnd: HWND,
    drag_init_mon: HMONITOR,
    drag_init_w: i32,
    drag_init_h: i32,
    drag_init_vis: Rect,
    drag_release_ticks: u32,
    top_edge_armed: bool,
    overlay_visible: bool,
    flyout_active: bool,
    flyout_target: HWND,
    overlay_work: Rect,
    overlay_mon_num: usize,
    overlay_ori: Orientation,
    overlay_zones: ZoneList,
    hovered_zone: i32,
    splitter_visible: bool,
    splitter_dragging: bool,
    splitter_anchor: i32,
    last_hover_pt: POINT,
    help_open: bool,
    top_edge_enabled: bool,
    split_resize_enabled: bool,
    auto_restore: bool,
    minimize_on_unplug: bool,
    session_locked: bool,
    display_off: bool,
    suspended: bool,
    monitors_dropped: bool,
    restore_pending: bool,
    restore_attempts: u32,
    restore_settled_passes: u32,
    restore_last_sig: u64,
    last_mon_count: usize,
    wts_unregister: Option<WtsUnregisterFn>,
    wts_ok: bool,
    pwr_handle: HANDLE,
    pwr_handle_win7: HANDLE,
    pwr_unregister: Option<UnregPowerNotifyFn>,
    dpms_ok: bool,
    get_dpi_for_mon: Option<GetDpiForMonitorFn>,
    hook_ok: bool,
    hotkeys_failed: usize,
}

static mut HELP_BUF: WideBuf<2048> = WideBuf::new();
static mut TOPOLOGY_BANK: TopologyBank = TopologyBank::empty();
static mut MANUAL_SNAPSHOT: WindowSnapshot = WindowSnapshot::empty();
static mut LINKED_NEIGHBORS: LinkedNeighborList = LinkedNeighborList::empty();
static mut TEMP_SNAPSHOT: WindowSnapshot = WindowSnapshot::empty();
static mut GROUP_BOXES: [WindowBox; MAX_GROUP_WINDOWS] = [WindowBox::empty(); MAX_GROUP_WINDOWS];
static mut GROUP_LEN: usize = 0;
static mut ACTIVE_SEAM: ActiveSeam = ActiveSeam::empty();

static mut STATE: AppState = AppState {
    host_hwnd: null_mut(),
    overlay_hwnd: null_mut(),
    splitter_hwnd: null_mut(),
    tray_icon: null_mut(),
    wm_taskbar_created: 0,
    dwm_get_attr: None,
    landscape_layout: LayoutKind::ThreeColumns,
    portrait_layout: PortraitLayoutKind::ThreeRows,
    dragging_hwnd: null_mut(),
    drag_init_mon: null_mut(),
    drag_init_w: 0,
    drag_init_h: 0,
    drag_init_vis: Rect::new(0, 0, 0, 0),
    drag_release_ticks: 0,
    top_edge_armed: false,
    overlay_visible: false,
    flyout_active: false,
    flyout_target: null_mut(),
    overlay_work: Rect::new(0, 0, 0, 0),
    overlay_mon_num: 1,
    overlay_ori: Orientation::Landscape,
    overlay_zones: ZoneList::empty(),
    hovered_zone: -1,
    splitter_visible: false,
    splitter_dragging: false,
    splitter_anchor: 0,
    last_hover_pt: POINT { x: -99999, y: -99999 },
    help_open: false,
    top_edge_enabled: true,
    split_resize_enabled: true,
    auto_restore: true,
    minimize_on_unplug: true,
    session_locked: false,
    display_off: false,
    suspended: false,
    monitors_dropped: false,
    restore_pending: false,
    restore_attempts: 0,
    restore_settled_passes: 0,
    restore_last_sig: 0,
    last_mon_count: 1,
    wts_unregister: None,
    wts_ok: false,
    pwr_handle: null_mut(),
    pwr_handle_win7: null_mut(),
    pwr_unregister: None,
    dpms_ok: false,
    get_dpi_for_mon: None,
    hook_ok: false,
    hotkeys_failed: 0,
};

fn encode_utf8_wide<const N: usize>(s: &str, buf: &mut [u16; N]) -> usize {
    if N == 0 { return 0; }
    let mut len = 0usize;
    for u in s.encode_utf16() {
        if len + 1 >= N { break; }
        buf[len] = u;
        len += 1;
    }
    buf[len] = 0;
    len
}

fn wide_eq_ascii(wide: &[u16], len: usize, ascii: &str) -> bool {
    let b = ascii.as_bytes();
    if len != b.len() { return false; }
    let mut i = 0;
    while i < len {
        if wide[i] != b[i] as u16 { return false; }
        i += 1;
    }
    true
}

const fn rgb(r: u8, g: u8, b: u8) -> DWORD {
    (r as DWORD) | ((g as DWORD) << 8) | ((b as DWORD) << 16)
}

/// Load an optional OS DLL strictly from `%SystemRoot%\System32\<name>` to prevent DLL hijacking when elevated.
/// Works identically on Windows 7 SP1 (even without KB2533623), 8.1, 10, and 11.
unsafe fn load_system_dll(name: &str) -> HMODULE {
    let mut sys_dir = [0u16; 260];
    let len = GetSystemDirectoryW(sys_dir.as_mut_ptr(), 256) as usize;
    if len == 0 || len >= 256 {
        return null_mut();
    }
    let mut path = WideBuf::<320>::new();
    let mut i = 0;
    while i < len {
        path.push_u16(sys_dir[i]);
        i += 1;
    }
    if sys_dir[len - 1] != b'\\' as u16 {
        path.push_u16(b'\\' as u16);
    }
    path.push_str(name);
    LoadLibraryW(path.as_ptr())
}

unsafe fn enable_dpi_awareness() -> Option<GetDpiForMonitorFn> {
    let shcore = load_system_dll("shcore.dll");
    let get_dpi_fn: Option<GetDpiForMonitorFn> = if !shcore.is_null() {
        let p = GetProcAddress(shcore, b"GetDpiForMonitor\0".as_ptr());
        if p.is_null() { None } else { Some(core::mem::transmute(p)) }
    } else {
        None
    };

    // 1. Windows 10 1703+ / 11: Per-Monitor DPI Aware v2
    let mut u32_name = [0u16; 16];
    encode_utf8_wide("user32.dll", &mut u32_name);
    let user32 = GetModuleHandleW(u32_name.as_ptr());
    if !user32.is_null() {
        let proc = GetProcAddress(user32, b"SetProcessDpiAwarenessContext\0".as_ptr());
        if !proc.is_null() {
            let f: unsafe extern "system" fn(isize) -> BOOL = core::mem::transmute(proc);
            if f(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) != 0 {
                return get_dpi_fn;
            }
        }
    }
    // 2. Windows 8.1 / early Win10: Per-Monitor DPI Aware v1 (Shcore.dll)
    if !shcore.is_null() {
        let proc = GetProcAddress(shcore, b"SetProcessDpiAwareness\0".as_ptr());
        if !proc.is_null() {
            let f: SetProcessDpiAwarenessFn = core::mem::transmute(proc);
            if f(PROCESS_PER_MONITOR_DPI_AWARE) == 0 {
                return get_dpi_fn;
            }
        }
    }
    // 3. Windows 7 SP1 fallback: System DPI Aware
    SetProcessDPIAware();
    get_dpi_fn
}

unsafe fn get_monitor_dpi(mon: HMONITOR) -> u32 {
    if !mon.is_null() {
        if let Some(f) = STATE.get_dpi_for_mon {
            let mut dx: UINT = 96;
            let mut dy: UINT = 96;
            if f(mon, MDT_EFFECTIVE_DPI, &mut dx, &mut dy) == 0 && (96..=384).contains(&dx) {
                return dx;
            }
        }
    }
    96
}

unsafe fn load_dwm_function() -> Option<DwmGetWindowAttributeFn> {
    let hmod = load_system_dll("dwmapi.dll");
    if hmod.is_null() { return None; }
    let p = GetProcAddress(hmod, b"DwmGetWindowAttribute\0".as_ptr());
    if p.is_null() { None } else { Some(core::mem::transmute(p)) }
}

unsafe fn register_session_lock_notifications(hwnd: HWND) -> (bool, Option<WtsUnregisterFn>) {
    let hmod = load_system_dll("wtsapi32.dll");
    if hmod.is_null() { return (false, None); }
    let reg_p = GetProcAddress(hmod, b"WTSRegisterSessionNotification\0".as_ptr());
    let unreg_p = GetProcAddress(hmod, b"WTSUnRegisterSessionNotification\0".as_ptr());
    let ok = if !reg_p.is_null() {
        let reg: WtsRegisterFn = core::mem::transmute(reg_p);
        reg(hwnd, NOTIFY_FOR_THIS_SESSION) != 0
    } else {
        false
    };
    let unreg = if unreg_p.is_null() { None } else { Some(core::mem::transmute(unreg_p)) };
    (ok, unreg)
}

unsafe fn register_display_power_notifications(hwnd: HWND) -> (HANDLE, HANDLE, Option<UnregPowerNotifyFn>) {
    let mut u32_name = [0u16; 16];
    encode_utf8_wide("user32.dll", &mut u32_name);
    let user32 = GetModuleHandleW(u32_name.as_ptr());
    if user32.is_null() { return (null_mut(), null_mut(), None); }
    let reg_p = GetProcAddress(user32, b"RegisterPowerSettingNotification\0".as_ptr());
    let unreg_p = GetProcAddress(user32, b"UnregisterPowerSettingNotification\0".as_ptr());
    let (h_win8, h_win7) = if !reg_p.is_null() {
        let reg: RegPowerNotifyFn = core::mem::transmute(reg_p);
        let h1 = reg(hwnd, &GUID_CONSOLE_DISPLAY_STATE, DEVICE_NOTIFY_WINDOW_HANDLE);
        let h2 = reg(hwnd, &GUID_MONITOR_POWER_ON, DEVICE_NOTIFY_WINDOW_HANDLE);
        (h1, h2)
    } else {
        (null_mut(), null_mut())
    };
    let unreg = if unreg_p.is_null() { None } else { Some(core::mem::transmute(unreg_p)) };
    (h_win8, h_win7, unreg)
}

unsafe fn read_reg_dword_key(subkey: &str, value_name: &str) -> Option<DWORD> {
    let mut sub = [0u16; 40];
    let mut val = [0u16; 32];
    encode_utf8_wide(subkey, &mut sub);
    encode_utf8_wide(value_name, &mut val);
    let mut hkey: HKEY = null_mut();
    if RegOpenKeyExW(HKEY_CURRENT_USER, sub.as_ptr(), 0, KEY_READ, &mut hkey) == 0 {
        let mut data: DWORD = 0;
        let mut cb: DWORD = size_of::<DWORD>() as DWORD;
        let ok = RegQueryValueExW(hkey, val.as_ptr(), null_mut(), null_mut(), &mut data as *mut DWORD as *mut u8, &mut cb);
        RegCloseKey(hkey);
        if ok == 0 { return Some(data); }
    }
    None
}

unsafe fn read_reg_dword(value_name: &str) -> Option<DWORD> {
    read_reg_dword_key("Software\\AeroSnap11", value_name)
        .or_else(|| read_reg_dword_key("Software\\SnapZones0", value_name))
}

unsafe fn write_reg_dword(value_name: &str, data: DWORD) {
    let mut sub = [0u16; 40];
    let mut val = [0u16; 32];
    encode_utf8_wide("Software\\AeroSnap11", &mut sub);
    encode_utf8_wide(value_name, &mut val);
    let mut hkey: HKEY = null_mut();
    if RegCreateKeyExW(HKEY_CURRENT_USER, sub.as_ptr(), 0, null(), 0, KEY_WRITE, null(), &mut hkey, null_mut()) == 0 {
        RegSetValueExW(hkey, val.as_ptr(), 0, REG_DWORD, &data as *const DWORD as *const u8, size_of::<DWORD>() as DWORD);
        RegCloseKey(hkey);
    }
}

unsafe fn load_bool_pref(name: &str, default_val: bool) -> bool {
    match read_reg_dword(name) {
        Some(v) => v != 0,
        None => default_val,
    }
}

unsafe fn save_bool_pref(name: &str, enabled: bool) {
    write_reg_dword(name, if enabled { 1 } else { 0 });
}

unsafe fn load_saved_layouts() -> (LayoutKind, PortraitLayoutKind) {
    let land = match read_reg_dword("LayoutLandscape").or_else(|| read_reg_dword("Layout")) {
        Some(v) => LayoutKind::from_index(v as usize),
        None => LayoutKind::ThreeColumns,
    };
    let port = match read_reg_dword("LayoutPortrait") {
        Some(v) => PortraitLayoutKind::from_index(v as usize),
        None => PortraitLayoutKind::ThreeRows,
    };
    (land, port)
}

unsafe fn create_tray_grid_icon() -> HICON {
    let size = 32i32;
    let mut bmi: BITMAPINFO = zeroed();
    bmi.bmi_header.bi_size = size_of::<BITMAPINFOHEADER>() as DWORD;
    bmi.bmi_header.bi_width = size;
    bmi.bmi_header.bi_height = -size;
    bmi.bmi_header.bi_planes = 1;
    bmi.bmi_header.bi_bit_count = 32;

    let mut bits: *mut c_void = null_mut();
    let hbm_color = CreateDIBSection(null_mut(), &bmi, 0, &mut bits, null_mut(), 0);
    if !hbm_color.is_null() && !bits.is_null() {
        let pixels = core::slice::from_raw_parts_mut(bits as *mut u32, (size * size) as usize);
        let mut y = 0;
        while y < size {
            let mut x = 0;
            while x < size {
                let border = x < 2 || x >= size - 2 || y < 2 || y >= size - 2;
                let v_split = (x == 14 || x == 15) && y >= 3 && y < size - 3;
                let h_split = (y == 15 || y == 16) && x > 15 && x < size - 3;
                pixels[(y * size + x) as usize] = if border {
                    0xFF_38_BD_F8
                } else if v_split || h_split {
                    0xFF_FF_FF_FF
                } else if x < 14 {
                    0xFF_00_78_D4 // Win11 Accent Blue left pane
                } else {
                    0xFF_02_84_C7 // Dual stacked right panes
                };
                x += 1;
            }
            y += 1;
        }
    }
    let hbm_mask = CreateBitmap(size, size, 1, 1, null());
    let ii = ICONINFO { f_icon: 1, x_hotspot: 0, y_hotspot: 0, hbm_mask, hbm_color };
    let icon = CreateIconIndirect(&ii);
    if !hbm_color.is_null() { DeleteObject(hbm_color); }
    if !hbm_mask.is_null() { DeleteObject(hbm_mask); }
    icon
}

unsafe extern "system" fn enum_monitors_proc(hmon: HMONITOR, _hdc: HDC, _lprc: *mut Rect, dw_data: LPARAM) -> BOOL {
    let list = &mut *(dw_data as *mut MonitorList);
    let mut mi: MONITORINFO = zeroed();
    mi.cb_size = size_of::<MONITORINFO>() as DWORD;
    if GetMonitorInfoW(hmon, &mut mi) != 0 {
        list.push(MonitorEntry {
            work: mi.rc_work,
            is_primary: (mi.dw_flags & MONITORINFOF_PRIMARY) != 0,
        });
    }
    1
}

unsafe fn enumerate_monitors() -> MonitorList {
    let mut list = MonitorList::empty();
    EnumDisplayMonitors(null_mut(), null(), enum_monitors_proc, &mut list as *mut MonitorList as LPARAM);
    list.sort_spatial();
    list
}

unsafe fn monitor_work_area_from_point(pt: POINT) -> Option<Rect> {
    let mon = MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST);
    if mon.is_null() { return None; }
    let mut mi: MONITORINFO = zeroed();
    mi.cb_size = size_of::<MONITORINFO>() as DWORD;
    if GetMonitorInfoW(mon, &mut mi) != 0 { Some(mi.rc_work) } else { None }
}

unsafe fn monitor_work_area_from_window(hwnd: HWND) -> Option<Rect> {
    let mon = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
    if mon.is_null() { return None; }
    let mut mi: MONITORINFO = zeroed();
    mi.cb_size = size_of::<MONITORINFO>() as DWORD;
    if GetMonitorInfoW(mon, &mut mi) != 0 { Some(mi.rc_work) } else { None }
}

unsafe fn monitor_number_for_work(work: Rect) -> usize {
    let list = enumerate_monitors();
    match list.find_by_work(work) {
        Some(idx) => idx + 1,
        None => 1,
    }
}

unsafe fn is_window_cloaked(hwnd: HWND) -> bool {
    if let Some(f) = STATE.dwm_get_attr {
        let mut cloaked: DWORD = 0;
        if f(hwnd, DWMWA_CLOAKED, &mut cloaked as *mut DWORD as *mut c_void, size_of::<DWORD>() as DWORD) == 0 {
            return cloaked != 0;
        }
    }
    false
}

unsafe fn is_system_shell_class(hwnd: HWND) -> bool {
    let mut cls = [0u16; 64];
    let len = GetClassNameW(hwnd, cls.as_mut_ptr(), 64) as usize;
    if len > 0 {
        return wide_eq_ascii(&cls, len, "Shell_TrayWnd")
            || wide_eq_ascii(&cls, len, "Shell_SecondaryTrayWnd")
            || wide_eq_ascii(&cls, len, "Progman")
            || wide_eq_ascii(&cls, len, "WorkerW")
            || wide_eq_ascii(&cls, len, "Windows.UI.Core.CoreWindow");
    }
    false
}

unsafe fn is_borderless_fullscreen(hwnd: HWND, outer: Rect) -> bool {
    let style = GetWindowLongW(hwnd, GWL_STYLE) as DWORD;
    if (style & WS_CAPTION) != 0 {
        return false;
    }
    let mon = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
    if mon.is_null() { return false; }
    let mut mi: MONITORINFO = zeroed();
    mi.cb_size = size_of::<MONITORINFO>() as DWORD;
    if GetMonitorInfoW(mon, &mut mi) == 0 { return false; }
    let mr = mi.rc_monitor;
    outer.left <= mr.left && outer.top <= mr.top && outer.right >= mr.right && outer.bottom >= mr.bottom
}

/// Top-level real application window eligible for Always-on-Top Pin (does not require WS_THICKFRAME).
unsafe fn is_valid_top_window(hwnd: HWND) -> bool {
    if hwnd.is_null() || IsWindow(hwnd) == 0 || IsWindowVisible(hwnd) == 0 {
        return false;
    }
    if hwnd == STATE.host_hwnd || hwnd == STATE.overlay_hwnd || hwnd == STATE.splitter_hwnd {
        return false;
    }
    if IsHungAppWindow(hwnd) != 0 || is_window_cloaked(hwnd) {
        return false;
    }
    let style = GetWindowLongW(hwnd, GWL_STYLE) as DWORD;
    let ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE) as DWORD;
    if (style & WS_CHILD) != 0 || (ex_style & WS_EX_TOOLWINDOW) != 0 {
        return false;
    }
    if is_system_shell_class(hwnd) {
        return false;
    }
    true
}

/// Resizable unowned non-fullscreen window safe for snapping, split-resize, and layout restoration.
unsafe fn is_snappable_window(hwnd: HWND) -> bool {
    if !is_valid_top_window(hwnd) {
        return false;
    }
    let style = GetWindowLongW(hwnd, GWL_STYLE) as DWORD;
    if (style & WS_THICKFRAME) == 0 {
        return false;
    }
    // Skip owned popups / modal dialogs / floating CAD tool palettes
    if !GetWindow(hwnd, GW_OWNER).is_null() {
        return false;
    }
    let mut outer = Rect::default();
    !(GetWindowRect(hwnd, &mut outer) != 0 && is_borderless_fullscreen(hwnd, outer))
}

/// Any visible non-cloaked top-level window (including Maximized / Fullscreen / owned dialogs)
/// that visually occludes background windows in Z-order.
unsafe fn is_occluder_window(hwnd: HWND) -> bool {
    if hwnd.is_null() || IsWindow(hwnd) == 0 || IsWindowVisible(hwnd) == 0 || IsIconic(hwnd) != 0 {
        return false;
    }
    if hwnd == STATE.host_hwnd || hwnd == STATE.overlay_hwnd || hwnd == STATE.splitter_hwnd {
        return false;
    }
    let style = GetWindowLongW(hwnd, GWL_STYLE) as DWORD;
    let ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE) as DWORD;
    if (style & WS_CHILD) != 0 || (ex_style & WS_EX_TOOLWINDOW) != 0 {
        return false;
    }
    if is_system_shell_class(hwnd) || is_window_cloaked(hwnd) {
        return false;
    }
    true
}

unsafe fn get_window_identity(hwnd: HWND) -> (u32, u32, u32, u64) {
    let mut pid: DWORD = 0;
    GetWindowThreadProcessId(hwnd, &mut pid);
    if pid == 0 {
        return (0, 0, 0, 0);
    }
    let mut cls = [0u16; 64];
    let clen = GetClassNameW(hwnd, cls.as_mut_ptr(), 64) as usize;
    let mut chash: u64 = 0xcbf2_9ce4_8422_2325;
    let mut i = 0;
    while i < clen {
        chash ^= cls[i] as u64;
        chash = chash.wrapping_mul(0x0000_0100_0000_01b3);
        i += 1;
    }
    if clen == 0 { chash = 0; }
    let hproc = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
    if hproc.is_null() {
        return (pid, 0, 0, chash);
    }
    let mut ct = FILETIME::default();
    let mut et = FILETIME::default();
    let mut kt = FILETIME::default();
    let mut ut = FILETIME::default();
    let ok = GetProcessTimes(hproc, &mut ct, &mut et, &mut kt, &mut ut);
    CloseHandle(hproc);
    if ok != 0 {
        (pid, ct.dw_low_date_time, ct.dw_high_date_time, chash)
    } else {
        (pid, 0, 0, chash)
    }
}

unsafe fn get_visible_rect(hwnd: HWND) -> Option<(Rect, Rect)> {
    let mut outer = Rect::default();
    if GetWindowRect(hwnd, &mut outer) == 0 {
        return None;
    }
    let mut vis = outer;
    if let Some(f) = STATE.dwm_get_attr {
        let mut ext = Rect::default();
        if f(hwnd, DWMWA_EXTENDED_FRAME_BOUNDS, &mut ext as *mut Rect as *mut c_void, size_of::<Rect>() as DWORD) == 0 {
            vis = ext;
        }
    }
    Some((outer, vis))
}

unsafe fn snap_window_to_rect(hwnd: HWND, target: Rect) {
    if !is_snappable_window(hwnd) {
        return;
    }
    if IsZoomed(hwnd) != 0 || IsIconic(hwnd) != 0 {
        ShowWindow(hwnd, SW_RESTORE);
    }
    SetWindowPos(
        hwnd, null_mut(),
        target.left, target.top, target.width(), target.height(),
        SWP_NOZORDER | SWP_NOACTIVATE,
    );
    if let Some((win_rect, ext_rect)) = get_visible_rect(hwnd) {
        let comp = compute_compensated_rect(target, win_rect, ext_rect);
        let mons = enumerate_monitors();
        let final_rect = if let Some(work) = monitor_work_area_from_window(hwnd) {
            clamp_compensated_for_adjacent_monitors(target, comp, work, &mons)
        } else {
            comp
        };
        if final_rect != target {
            SetWindowPos(
                hwnd, null_mut(),
                final_rect.left, final_rect.top, final_rect.width(), final_rect.height(),
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
    }
}

// === Win11 Shared-Edge Split Resize ===

unsafe extern "system" fn enum_neighbors_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let target = lparam as HWND;
    if hwnd == target || !is_snappable_window(hwnd) || IsIconic(hwnd) != 0 || IsZoomed(hwnd) != 0 {
        return 1;
    }
    if MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) != STATE.drag_init_mon {
        return 1;
    }
    if let Some((outer, vis)) = get_visible_rect(hwnd) {
        if let Some(edge) = detect_shared_edge(STATE.drag_init_vis, vis) {
            let list = &mut *core::ptr::addr_of_mut!(LINKED_NEIGHBORS);
            list.push(LinkedNeighbor {
                hwnd_raw: hwnd as usize,
                edge,
                orig_vis: vis,
                orig_outer: outer,
                last_vis: vis,
            });
        }
    }
    1
}

unsafe fn capture_linked_neighbors(target: HWND) {
    (*core::ptr::addr_of_mut!(LINKED_NEIGHBORS)).clear();
    if !STATE.split_resize_enabled || IsZoomed(target) != 0 {
        return;
    }
    EnumWindows(enum_neighbors_proc, target as LPARAM);
}

unsafe fn sync_linked_neighbors(active_hwnd: HWND) {
    if !STATE.split_resize_enabled { return; }
    let list = &mut *core::ptr::addr_of_mut!(LINKED_NEIGHBORS);
    if list.len == 0 { return; }
    let Some((_cur_outer, cur_vis)) = get_visible_rect(active_hwnd) else { return; };
    let mons = enumerate_monitors();
    let work_opt = monitor_work_area_from_window(active_hwnd);
    let mut i = 0;
    while i < list.len {
        let nb = list.items[i];
        let nb_hwnd = nb.hwnd_raw as HWND;
        if is_snappable_window(nb_hwnd) && IsIconic(nb_hwnd) == 0 && IsZoomed(nb_hwnd) == 0 {
            if let Some(new_vis) = compute_synced_neighbor_rect(STATE.drag_init_vis, cur_vis, nb) {
                if new_vis != nb.last_vis {
                    let comp = compute_compensated_rect(new_vis, nb.orig_outer, nb.orig_vis);
                    let target_outer = if let Some(work) = work_opt {
                        clamp_compensated_for_adjacent_monitors(new_vis, comp, work, &mons)
                    } else {
                        comp
                    };
                    if SetWindowPos(
                        nb_hwnd, null_mut(),
                        target_outer.left, target_outer.top, target_outer.width(), target_outer.height(),
                        SWP_NOZORDER | SWP_NOACTIVATE,
                    ) != 0 {
                        // Read back real visible rect so min-size refusals never desync last_vis
                        if let Some((_ao, av)) = get_visible_rect(nb_hwnd) {
                            list.items[i].last_vis = av;
                        } else {
                            list.items[i].last_vis = new_vis;
                        }
                    }
                }
            }
        }
        i += 1;
    }
}

// === Win11 Snap Group Raise (Win+Alt+G) & Adjacent Swap (Win+Alt+S) & Always-on-Top (Win+Alt+T) ===

unsafe extern "system" fn enum_monitor_windows_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let target_mon = lparam as HMONITOR;
    if !is_occluder_window(hwnd) {
        return 1;
    }
    if MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) != target_mon {
        return 1;
    }
    let len = *core::ptr::addr_of!(GROUP_LEN);
    if len >= MAX_GROUP_WINDOWS {
        return 0;
    }
    if let Some((outer, vis)) = get_visible_rect(hwnd) {
        if vis.width() > 20 && vis.height() > 20 {
            // Maximized, borderless-fullscreen, owned, or fixed-size windows remain as Z-order occluders
            // (is_snappable = false) so splitter NEVER pops through foreground apps!
            let snappable = IsZoomed(hwnd) == 0 && is_snappable_window(hwnd);
            let boxes = &mut *core::ptr::addr_of_mut!(GROUP_BOXES);
            boxes[len] = WindowBox { hwnd_raw: hwnd as usize, vis, outer, is_snappable: snappable };
            *core::ptr::addr_of_mut!(GROUP_LEN) = len + 1;
        }
    }
    1
}

unsafe fn collect_monitor_window_boxes(active: HWND) -> Option<(usize, usize)> {
    *core::ptr::addr_of_mut!(GROUP_LEN) = 0;
    let mon = MonitorFromWindow(active, MONITOR_DEFAULTTONEAREST);
    EnumWindows(enum_monitor_windows_proc, mon as LPARAM);
    let len = *core::ptr::addr_of!(GROUP_LEN);
    let boxes = &*core::ptr::addr_of!(GROUP_BOXES);
    let mut i = 0;
    while i < len {
        if boxes[i].hwnd_raw == active as usize {
            return Some((len, i));
        }
        i += 1;
    }
    None
}

unsafe fn raise_active_snap_group() {
    let active = GetForegroundWindow();
    if !is_snappable_window(active) { return; }
    let Some((len, seed_idx)) = collect_monitor_window_boxes(active) else { return; };
    let boxes = core::slice::from_raw_parts(core::ptr::addr_of!(GROUP_BOXES) as *const WindowBox, len);
    let mut members = [0usize; MAX_GROUP_WINDOWS];
    let count = find_snap_group_members(boxes, seed_idx, &mut members);
    if count <= 1 { return; }
    let mut i = 0;
    while i < count {
        let h = boxes[members[i]].hwnd_raw as HWND;
        if h != active {
            SetWindowPos(h, HWND_TOP, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
        }
        i += 1;
    }
    SetWindowPos(active, HWND_TOP, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE);
    SetForegroundWindow(active);
}

unsafe fn swap_active_with_adjacent_window() {
    let active = GetForegroundWindow();
    if !is_snappable_window(active) || IsZoomed(active) != 0 { return; }
    let Some((len, seed_idx)) = collect_monitor_window_boxes(active) else { return; };
    if len <= 1 { return; }
    let boxes = core::slice::from_raw_parts(core::ptr::addr_of!(GROUP_BOXES) as *const WindowBox, len);
    let a_box = boxes[seed_idx];

    // Only swap with a flush snappable neighbor sharing an edge (never jump to an unrelated floating window)
    let mut partner_idx: Option<usize> = None;
    let mut i = 0;
    while i < len {
        if i != seed_idx && boxes[i].is_snappable && detect_shared_edge(a_box.vis, boxes[i].vis).is_some() {
            partner_idx = Some(i);
            break;
        }
        i += 1;
    }
    if let Some(p_idx) = partner_idx {
        let b_box = boxes[p_idx];
        let b_hwnd = b_box.hwnd_raw as HWND;
        snap_window_to_rect(active, b_box.vis);
        snap_window_to_rect(b_hwnd, a_box.vis);
        SetForegroundWindow(active);
        capture_window_snapshot(false);
    }
}

unsafe fn toggle_foreground_always_on_top() {
    let hwnd = GetForegroundWindow();
    if !is_valid_top_window(hwnd) { return; }
    let ex = GetWindowLongW(hwnd, GWL_EXSTYLE) as DWORD;
    let is_top = (ex & WS_EX_TOPMOST) != 0;
    SetWindowPos(
        hwnd,
        if is_top { HWND_NOTOPMOST } else { HWND_TOPMOST },
        0, 0, 0, 0,
        SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
    );
}

// === Win11 21H2 Multi-Topology Display Memory & Minimize-on-Unplug ===

unsafe extern "system" fn enum_windows_snapshot_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
    if !is_snappable_window(hwnd) || IsIconic(hwnd) != 0 {
        return 1;
    }
    let mut wr = Rect::default();
    if GetWindowRect(hwnd, &mut wr) == 0 || wr.width() <= 40 || wr.height() <= 40 {
        return 1;
    }
    let (pid, ct_lo, ct_hi, chash) = get_window_identity(hwnd);
    if pid == 0 || (ct_lo == 0 && ct_hi == 0) || chash == 0 {
        return 1;
    }
    let mut wp: WINDOWPLACEMENT = zeroed();
    wp.length = size_of::<WINDOWPLACEMENT>() as UINT;
    let has_wp = GetWindowPlacement(hwnd, &mut wp) != 0;
    let snap = &mut *(lparam as *mut WindowSnapshot);
    snap.push(SavedWindow {
        hwnd_raw: hwnd as usize,
        pid,
        create_time_lo: ct_lo,
        create_time_hi: ct_hi,
        class_hash: chash,
        rect: wr,
        normal_rect: if has_wp { wp.rc_normal_position } else { wr },
        has_normal_rect: has_wp,
        is_zoomed: IsZoomed(hwnd) != 0,
        auto_minimized: false,
    });
    1
}

unsafe fn capture_window_snapshot(manual: bool) {
    let mons = enumerate_monitors();
    if !manual
        && !should_capture_snapshot(
            mons.len,
            STATE.session_locked,
            STATE.display_off,
            STATE.suspended,
            STATE.restore_pending,
        )
    {
        return;
    }
    if mons.len < 2 { return; }
    let snap = &mut *core::ptr::addr_of_mut!(TEMP_SNAPSHOT);
    snap.clear(mons.len, mons.topology_signature());
    EnumWindows(enum_windows_snapshot_proc, snap as *mut WindowSnapshot as LPARAM);
    if snap.len > 0 {
        if manual {
            // Preserve user's explicit Save independently from 2.5s periodic auto-capture
            core::ptr::copy_nonoverlapping(snap as *const WindowSnapshot, core::ptr::addr_of_mut!(MANUAL_SNAPSHOT), 1);
            (*core::ptr::addr_of_mut!(TOPOLOGY_BANK)).upsert(&*snap);
            STATE.monitors_dropped = false;
            STATE.restore_pending = false;
        } else {
            (*core::ptr::addr_of_mut!(TOPOLOGY_BANK)).upsert(&*snap);
        }
    }
}

/// Win11 21H2 "Minimize windows when a monitor is disconnected":
/// Minimizes windows whose pre-disconnect home was on a now-missing monitor, flagging them for auto-restore.
unsafe fn minimize_windows_from_missing_monitors(current_mons: &MonitorList) {
    if !STATE.minimize_on_unplug || STATE.session_locked || STATE.display_off || STATE.suspended {
        return;
    }
    let bank = &mut *core::ptr::addr_of_mut!(TOPOLOGY_BANK);
    let Some(snap) = bank.find_last_mut() else { return; };
    let mut i = 0;
    while i < snap.len {
        let entry = &mut snap.items[i];
        if !rect_visible_on_monitors(entry.rect, current_mons) {
            let h = entry.hwnd_raw as HWND;
            if is_snappable_window(h) && IsIconic(h) == 0 {
                let (pid, ct_lo, ct_hi, chash) = get_window_identity(h);
                if entry.matches_identity(pid, ct_lo, ct_hi, chash) {
                    ShowWindow(h, SW_MINIMIZE);
                    entry.auto_minimized = true;
                }
            }
        }
        i += 1;
    }
}

unsafe fn apply_snapshot_restore(snap: &WindowSnapshot, mons: &MonitorList) {
    let mut i = 0;
    while i < snap.len {
        let entry = snap.items[i];
        let hwnd = entry.hwnd_raw as HWND;
        let alive = !hwnd.is_null()
            && IsWindow(hwnd) != 0
            && IsWindowVisible(hwnd) != 0
            && IsHungAppWindow(hwnd) == 0
            && !is_window_cloaked(hwnd);
        if alive && rect_visible_on_monitors(entry.rect, mons) {
            let (pid, ct_lo, ct_hi, chash) = get_window_identity(hwnd);
            if !entry.matches_identity(pid, ct_lo, ct_hi, chash) {
                i += 1;
                continue;
            }
            let iconic = IsIconic(hwnd) != 0;
            if iconic && !entry.auto_minimized {
                i += 1;
                continue;
            }
            if iconic && entry.auto_minimized {
                ShowWindow(hwnd, SW_RESTORE);
            }
            let mut cur_wr = Rect::default();
            let cur_zoomed = IsZoomed(hwnd) != 0;
            if GetWindowRect(hwnd, &mut cur_wr) != 0 && window_needs_restore(cur_wr, cur_zoomed, entry) {
                if entry.is_zoomed && entry.has_normal_rect {
                    // Preserve original rcNormalPosition when restoring maximized windows!
                    let mut wp: WINDOWPLACEMENT = zeroed();
                    wp.length = size_of::<WINDOWPLACEMENT>() as UINT;
                    if GetWindowPlacement(hwnd, &mut wp) != 0 {
                        wp.rc_normal_position = entry.normal_rect;
                        wp.show_cmd = SW_SHOWMAXIMIZED;
                        SetWindowPlacement(hwnd, &wp);
                    }
                } else {
                    if cur_zoomed {
                        ShowWindow(hwnd, SW_RESTORE);
                    }
                    SetWindowPos(
                        hwnd, null_mut(),
                        entry.rect.left, entry.rect.top, entry.rect.width(), entry.rect.height(),
                        SWP_NOZORDER | SWP_NOACTIVATE,
                    );
                    SetWindowPos(
                        hwnd, null_mut(),
                        entry.rect.left, entry.rect.top, entry.rect.width(), entry.rect.height(),
                        SWP_NOZORDER | SWP_NOACTIVATE,
                    );
                    if entry.is_zoomed {
                        ShowWindow(hwnd, SW_MAXIMIZE);
                    }
                }
            }
        }
        i += 1;
    }
}

unsafe fn restore_saved_window_snapshot(prefer_manual: bool) {
    let mons = enumerate_monitors();
    let sig = mons.topology_signature();
    if prefer_manual {
        let manual = &*core::ptr::addr_of!(MANUAL_SNAPSHOT);
        if manual.len > 0 && manual.monitor_sig == sig && manual.monitor_count == mons.len {
            apply_snapshot_restore(manual, &mons);
            return;
        }
    }
    let bank = &mut *core::ptr::addr_of_mut!(TOPOLOGY_BANK);
    let Some(snap_ref) = bank.find_for_topology(sig, mons.len) else { return; };
    core::ptr::copy_nonoverlapping(snap_ref as *const WindowSnapshot, core::ptr::addr_of_mut!(TEMP_SNAPSHOT), 1);
    apply_snapshot_restore(&*core::ptr::addr_of!(TEMP_SNAPSHOT), &mons);
    // Clear auto_minimized flags strictly on the matched topology slot
    if let Some(slot) = bank.find_for_topology_mut(sig, mons.len) {
        let mut k = 0;
        while k < slot.len {
            slot.items[k].auto_minimized = false;
            k += 1;
        }
    }
}

unsafe fn arm_restore_watcher() {
    let bank = &*core::ptr::addr_of!(TOPOLOGY_BANK);
    if !STATE.auto_restore || bank.len == 0 { return; }
    STATE.restore_pending = true;
    STATE.restore_attempts = 0;
    STATE.restore_settled_passes = 0;
    STATE.restore_last_sig = 0;
    SetTimer(STATE.host_hwnd, TIMER_RESTORE_CHECK, 750, null());
}

// === Win11 Visual Hover Splitter Handle (H+V, works 60 FPS even with DragFullWindows=0!) ===

unsafe fn hide_splitter() {
    if !STATE.splitter_visible { return; }
    STATE.splitter_visible = false;
    STATE.splitter_dragging = false;
    if !STATE.splitter_hwnd.is_null() {
        ShowWindow(STATE.splitter_hwnd, SW_HIDE);
    }
}

unsafe fn show_splitter(seam: ActiveSeam, anchor: i32) {
    *core::ptr::addr_of_mut!(ACTIVE_SEAM) = seam;
    STATE.splitter_anchor = anchor;
    STATE.splitter_visible = true;
    let r = seam.bar_rect;
    if !STATE.splitter_hwnd.is_null() {
        SetWindowPos(
            STATE.splitter_hwnd,
            HWND_TOPMOST,
            r.left, r.top, r.width(), r.height(),
            SWP_NOACTIVATE | SWP_SHOWWINDOW,
        );
        ShowWindow(STATE.splitter_hwnd, SW_SHOWNOACTIVATE);
        InvalidateRect(STATE.splitter_hwnd, null(), 1);
    }
}

unsafe fn apply_seam_drag(new_coord_raw: i32) {
    let seam = &mut *core::ptr::addr_of_mut!(ACTIVE_SEAM);
    let clamped = if new_coord_raw < seam.min_coord {
        seam.min_coord
    } else if new_coord_raw > seam.max_coord {
        seam.max_coord
    } else {
        new_coord_raw
    };
    if clamped == seam.coord {
        return;
    }

    let mons = enumerate_monitors();
    // Apply to all seam members, checking real achieved visible bounds for per-app min-size refusal
    let mut final_coord = clamped;
    let mut refused = false;
    let mut i = 0;
    while i < seam.member_len {
        let m = seam.members[i];
        let h = m.hwnd_raw as HWND;
        if is_snappable_window(h) && IsIconic(h) == 0 && IsZoomed(h) == 0 {
            let new_vis = compute_seam_member_rect(seam.axis, m, clamped);
            let comp = compute_compensated_rect(new_vis, m.orig_outer, m.orig_vis);
            let outer = if let Some(work) = monitor_work_area_from_window(h) {
                clamp_compensated_for_adjacent_monitors(new_vis, comp, work, &mons)
            } else {
                comp
            };
            SetWindowPos(
                h, null_mut(),
                outer.left, outer.top, outer.width(), outer.height(),
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
            if let Some((_ao, av)) = get_visible_rect(h) {
                match (seam.axis, m.is_before) {
                    (SeamAxis::Vertical, true) if av.right > final_coord + 2 => {
                        final_coord = av.right;
                        refused = true;
                    }
                    (SeamAxis::Vertical, false) if av.left < final_coord - 2 => {
                        final_coord = av.left;
                        refused = true;
                    }
                    (SeamAxis::Horizontal, true) if av.bottom > final_coord + 2 => {
                        final_coord = av.bottom;
                        refused = true;
                    }
                    (SeamAxis::Horizontal, false) if av.top < final_coord - 2 => {
                        final_coord = av.top;
                        refused = true;
                    }
                    _ => {}
                }
            }
        }
        i += 1;
    }

    // If any app refused to shrink past its real WM_GETMINMAXINFO min-size, snap all members to final_coord so GAP stays 0px!
    if refused && final_coord != clamped {
        let mut k = 0;
        while k < seam.member_len {
            let m = seam.members[k];
            let h = m.hwnd_raw as HWND;
            if is_snappable_window(h) && IsIconic(h) == 0 && IsZoomed(h) == 0 {
                let new_vis = compute_seam_member_rect(seam.axis, m, final_coord);
                let comp = compute_compensated_rect(new_vis, m.orig_outer, m.orig_vis);
                let outer = if let Some(work) = monitor_work_area_from_window(h) {
                    clamp_compensated_for_adjacent_monitors(new_vis, comp, work, &mons)
                } else {
                    comp
                };
                SetWindowPos(
                    h, null_mut(),
                    outer.left, outer.top, outer.width(), outer.height(),
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
            }
            k += 1;
        }
    }

    seam.coord = final_coord;
    seam.bar_rect = seam.compute_bar_rect(final_coord, STATE.splitter_anchor);
    let r = seam.bar_rect;
    if !STATE.splitter_hwnd.is_null() {
        SetWindowPos(STATE.splitter_hwnd, HWND_TOPMOST, r.left, r.top, r.width(), r.height(), SWP_NOACTIVATE);
    }
}

unsafe fn poll_seam_hover() {
    if !STATE.split_resize_enabled
        || STATE.splitter_dragging
        || !STATE.dragging_hwnd.is_null()
        || STATE.overlay_visible
        || STATE.session_locked
        || STATE.display_off
        || STATE.suspended
    {
        if !STATE.splitter_dragging {
            hide_splitter();
        }
        return;
    }
    // Don't pop splitter while left mouse button is already pressed for text selection etc.
    if (GetAsyncKeyState(VK_LBUTTON) as u16 & 0x8000) != 0 {
        return;
    }

    let mut pt = POINT::default();
    if GetCursorPos(&mut pt) == 0 { return; }

    // Zero-CPU idle early exit ONLY when splitter is hidden and cursor has not moved.
    // When splitter IS visible, always re-verify Z-order so keyboard Alt+Tab/Win+Up maximize hides it immediately (P1-NEW-06)!
    if !STATE.splitter_visible && pt.x == STATE.last_hover_pt.x && pt.y == STATE.last_hover_pt.y {
        return;
    }
    STATE.last_hover_pt = pt;

    *core::ptr::addr_of_mut!(GROUP_LEN) = 0;
    let mon = MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST);
    EnumWindows(enum_monitor_windows_proc, mon as LPARAM);
    let len = *core::ptr::addr_of!(GROUP_LEN);
    if len < 2 {
        hide_splitter();
        return;
    }
    let boxes = core::slice::from_raw_parts(core::ptr::addr_of!(GROUP_BOXES) as *const WindowBox, len);
    let dpi = get_monitor_dpi(mon);
    if let Some(seam) = detect_seam_at_cursor(boxes, pt.x, pt.y, dpi) {
        if STATE.splitter_visible {
            // Keep smooth pill position if cursor stayed on same seam; hide if newly occluded!
            let cur = *core::ptr::addr_of!(ACTIVE_SEAM);
            if cur.axis == seam.axis && (cur.coord - seam.coord).abs() <= 4 && cur.member_len == seam.member_len {
                return;
            }
        }
        let anchor = match seam.axis {
            SeamAxis::Vertical => pt.y,
            SeamAxis::Horizontal => pt.x,
        };
        show_splitter(seam, anchor);
    } else {
        hide_splitter();
    }
}

unsafe extern "system" fn splitter_wnd_proc(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_SETCURSOR => {
            let axis = (*core::ptr::addr_of!(ACTIVE_SEAM)).axis;
            let cid = match axis {
                SeamAxis::Vertical => IDC_SIZEWE,
                SeamAxis::Horizontal => IDC_SIZENS,
            };
            SetCursor(LoadCursorW(null_mut(), cid as *const u16));
            return 1;
        }
        WM_LBUTTONDOWN => {
            // Acquire mouse capture immediately so fast drags never drop WM_MOUSEMOVE during Z-order re-check
            SetCapture(hwnd);
            let mut pt = POINT::default();
            if GetCursorPos(&mut pt) != 0 {
                *core::ptr::addr_of_mut!(GROUP_LEN) = 0;
                let mon = MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST);
                EnumWindows(enum_monitor_windows_proc, mon as LPARAM);
                let len = *core::ptr::addr_of!(GROUP_LEN);
                let boxes = core::slice::from_raw_parts(core::ptr::addr_of!(GROUP_BOXES) as *const WindowBox, len);
                if let Some(fresh_seam) = detect_seam_at_cursor(boxes, pt.x, pt.y, get_monitor_dpi(mon)) {
                    *core::ptr::addr_of_mut!(ACTIVE_SEAM) = fresh_seam;
                    STATE.splitter_dragging = true;
                    InvalidateRect(hwnd, null(), 1);
                    return 0;
                }
            }
            ReleaseCapture();
            hide_splitter();
            return 0;
        }
        WM_MOUSEMOVE => {
            if STATE.splitter_dragging {
                let mut pt = POINT::default();
                if GetCursorPos(&mut pt) != 0 {
                    let axis = (*core::ptr::addr_of!(ACTIVE_SEAM)).axis;
                    let target = match axis {
                        SeamAxis::Vertical => pt.x,
                        SeamAxis::Horizontal => pt.y,
                    };
                    apply_seam_drag(target);
                }
            }
            return 0;
        }
        WM_LBUTTONUP => {
            if STATE.splitter_dragging {
                STATE.splitter_dragging = false;
                ReleaseCapture();
                capture_window_snapshot(false);
                InvalidateRect(hwnd, null(), 1);
            }
            return 0;
        }
        WM_CAPTURECHANGED => {
            if STATE.splitter_dragging {
                STATE.splitter_dragging = false;
                capture_window_snapshot(false);
                InvalidateRect(hwnd, null(), 1);
            }
            return 0;
        }
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = zeroed();
            let hdc = BeginPaint(hwnd, &mut ps);
            let seam = *core::ptr::addr_of!(ACTIVE_SEAM);
            let w = seam.bar_rect.width();
            let h = seam.bar_rect.height();
            let bg_col = if STATE.splitter_dragging { rgb(0, 120, 215) } else { rgb(30, 41, 59) };
            let brd_col = if STATE.splitter_dragging { rgb(255, 255, 255) } else { rgb(56, 189, 248) };
            let bg_br = CreateSolidBrush(bg_col);
            let pen = CreatePen(PS_SOLID, 2, brd_col);
            let ob = SelectObject(hdc, bg_br);
            let op = SelectObject(hdc, pen);
            Rectangle(hdc, 0, 0, w, h);
            SelectObject(hdc, ob);
            SelectObject(hdc, op);
            DeleteObject(bg_br);
            DeleteObject(pen);

            // Inner white grip pill bar
            let grip_br = CreateSolidBrush(rgb(248, 250, 252));
            let grip = match seam.axis {
                SeamAxis::Vertical => Rect::new(w / 2 - 2, h / 2 - 18, w / 2 + 2, h / 2 + 18),
                SeamAxis::Horizontal => Rect::new(w / 2 - 18, h / 2 - 2, w / 2 + 18, h / 2 + 2),
            };
            FillRect(hdc, &grip, grip_br);
            DeleteObject(grip_br);

            EndPaint(hwnd, &ps);
            return 0;
        }
        _ => {}
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

// === Overlay & Interactive Win+Z Flyout ===

unsafe fn set_overlay_interactive(interactive: bool) {
    let ov = STATE.overlay_hwnd;
    if ov.is_null() { return; }
    let base = WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW;
    let ex = if interactive { base } else { base | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE };
    SetWindowLongW(ov, GWL_EXSTYLE, ex as LONG);
    SetWindowPos(ov, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_FRAMECHANGED | SWP_NOACTIVATE);
}

unsafe fn show_overlay(work: Rect, mon_num: usize, zones: ZoneList, hovered: i32, interactive: bool) {
    STATE.overlay_work = work;
    STATE.overlay_mon_num = mon_num;
    STATE.overlay_ori = Orientation::from_rect(work);
    STATE.overlay_zones = zones;
    STATE.hovered_zone = hovered;
    STATE.overlay_visible = true;
    STATE.flyout_active = interactive;
    let overlay = STATE.overlay_hwnd;
    if !overlay.is_null() {
        set_overlay_interactive(interactive);
        SetWindowPos(
            overlay, HWND_TOPMOST,
            work.left, work.top, work.width(), work.height(),
            (if interactive { 0 } else { SWP_NOACTIVATE }) | SWP_SHOWWINDOW,
        );
        ShowWindow(overlay, if interactive { SW_SHOW } else { SW_SHOWNOACTIVATE });
        if interactive {
            SetForegroundWindow(overlay);
        }
        InvalidateRect(overlay, null(), 1);
        UpdateWindow(overlay);
    }
}

unsafe fn hide_overlay() {
    if !STATE.overlay_visible && !STATE.flyout_active {
        return;
    }
    STATE.overlay_visible = false;
    STATE.flyout_active = false;
    STATE.flyout_target = null_mut();
    STATE.hovered_zone = -1;
    if !STATE.overlay_hwnd.is_null() {
        set_overlay_interactive(false);
        ShowWindow(STATE.overlay_hwnd, SW_HIDE);
    }
}

unsafe fn open_interactive_flyout() {
    if STATE.flyout_active {
        hide_overlay();
        return;
    }
    let target = GetForegroundWindow();
    if !is_snappable_window(target) {
        return;
    }
    let Some(work) = monitor_work_area_from_window(target) else { return; };
    let mon_num = monitor_number_for_work(work);
    let zones = compute_oriented_zones(work, STATE.landscape_layout, STATE.portrait_layout);
    STATE.flyout_target = target;
    KillTimer(STATE.host_hwnd, TIMER_FLASH_HIDE);
    show_overlay(work, mon_num, zones, 0, true);
}

unsafe fn commit_flyout_zone(idx: usize) {
    let target = STATE.flyout_target;
    let rect = if idx < STATE.overlay_zones.len {
        Some(STATE.overlay_zones.items[idx])
    } else {
        None
    };
    hide_overlay();
    if let Some(r) = rect {
        if !target.is_null() {
            snap_window_to_rect(target, r);
            SetForegroundWindow(target);
            capture_window_snapshot(false);
        }
    }
}

// === Tray & Help UI ===

unsafe fn fill_tray_tip(nid: &mut NOTIFYICONDATAW) {
    let mons = enumerate_monitors();
    let (land_n, port_n) = mons.orientation_counts();
    let mut tip = WideBuf::<128>::new();
    tip.push_str("AeroSnap11 v1.1.0-beta.1 | ");
    tip.push_usize(mons.len);
    tip.push_str(" MH (");
    tip.push_usize(land_n);
    tip.push_str(" Ngang, ");
    tip.push_usize(port_n);
    tip.push_str(" Doc)");
    let mut i = 0;
    while i <= tip.len() && i < 128 {
        nid.sz_tip[i] = tip.data[i];
        i += 1;
    }
    nid.sz_tip[127] = 0;
}

unsafe fn add_tray_icon() {
    if STATE.host_hwnd.is_null() { return; }
    let mut nid: NOTIFYICONDATAW = zeroed();
    nid.cb_size = size_of::<NOTIFYICONDATAW>() as DWORD;
    nid.hwnd = STATE.host_hwnd;
    nid.u_id = 1;
    nid.u_flags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
    nid.u_callback_message = WM_TRAYICON;
    nid.h_icon = STATE.tray_icon;
    fill_tray_tip(&mut nid);
    Shell_NotifyIconW(NIM_ADD, &mut nid);
}

unsafe fn update_tray_tooltip() {
    if STATE.host_hwnd.is_null() { return; }
    let mut nid: NOTIFYICONDATAW = zeroed();
    nid.cb_size = size_of::<NOTIFYICONDATAW>() as DWORD;
    nid.hwnd = STATE.host_hwnd;
    nid.u_id = 1;
    nid.u_flags = NIF_TIP | NIF_ICON;
    nid.h_icon = STATE.tray_icon;
    fill_tray_tip(&mut nid);
    Shell_NotifyIconW(NIM_MODIFY, &mut nid);
}

unsafe fn is_autostart_enabled() -> bool {
    let mut sub = [0u16; 64];
    let mut val = [0u16; 16];
    encode_utf8_wide("Software\\Microsoft\\Windows\\CurrentVersion\\Run", &mut sub);
    encode_utf8_wide("AeroSnap11", &mut val);
    let mut hkey: HKEY = null_mut();
    if RegOpenKeyExW(HKEY_CURRENT_USER, sub.as_ptr(), 0, KEY_READ, &mut hkey) != 0 { return false; }
    let mut cb: DWORD = 0;
    let res = RegQueryValueExW(hkey, val.as_ptr(), null_mut(), null_mut(), null_mut(), &mut cb);
    RegCloseKey(hkey);
    res == 0 && cb > 0
}

unsafe fn set_autostart(enable: bool) {
    let mut sub = [0u16; 64];
    let mut val = [0u16; 16];
    encode_utf8_wide("Software\\Microsoft\\Windows\\CurrentVersion\\Run", &mut sub);
    encode_utf8_wide("AeroSnap11", &mut val);
    let mut hkey: HKEY = null_mut();
    if RegOpenKeyExW(HKEY_CURRENT_USER, sub.as_ptr(), 0, KEY_WRITE, &mut hkey) != 0 { return; }
    if enable {
        let mut raw = [0u16; 520];
        let len = GetModuleFileNameW(null_mut(), raw.as_mut_ptr(), 512) as usize;
        if len > 0 && len < 512 {
            let mut quoted = [0u16; 524];
            quoted[0] = b'"' as u16;
            let mut i = 0;
            while i < len { quoted[i + 1] = raw[i]; i += 1; }
            quoted[len + 1] = b'"' as u16;
            quoted[len + 2] = 0;
            RegSetValueExW(hkey, val.as_ptr(), 0, REG_SZ, quoted.as_ptr() as *const u8, ((len + 3) * 2) as DWORD);
        }
    } else {
        RegDeleteValueW(hkey, val.as_ptr());
    }
    RegCloseKey(hkey);
}

unsafe fn is_system_installed() -> bool {
    let mut raw = [0u16; 520];
    let len = GetModuleFileNameW(null_mut(), raw.as_mut_ptr(), 512) as usize;
    let needle = b"\\Program Files\\AeroSnap11\\";
    if len < needle.len() { return false; }
    let mut i = 0;
    while i + needle.len() <= len {
        let mut matched = true;
        let mut j = 0;
        while j < needle.len() {
            let a = raw[i + j];
            let b = needle[j] as u16;
            let a_lo = if a >= b'A' as u16 && a <= b'Z' as u16 { a + 32 } else { a };
            let b_lo = if b >= b'A' as u16 && b <= b'Z' as u16 { b + 32 } else { b };
            if a_lo != b_lo { matched = false; break; }
            j += 1;
        }
        if matched { return true; }
        i += 1;
    }
    false
}

unsafe fn show_quick_help_dialog() {
    if STATE.help_open { return; }
    STATE.help_open = true;

    let mons = enumerate_monitors();
    let (land_n, port_n) = mons.orientation_counts();

    let body = &mut *core::ptr::addr_of_mut!(HELP_BUF);
    body.clear();
    body.push_str("AeroSnap11 v1.1.0-beta.1 — Windows 11-Inspired Multi-Window Engine (Win7 SP1 / 8.1 / 10 / 11)\r\n");
    body.push_str("0px Đa màn hình • Kéo mép trên • Win+Z • Kéo mép chung H+V • Nhớ vị trí sau Win+L/DPMS\r\n");
    body.push_str("Runtime: Hook=");
    body.push_str(if STATE.hook_ok { "OK" } else { "ERR" });
    body.push_str(" | WTS=");
    body.push_str(if STATE.wts_ok { "OK" } else { "OFF" });
    body.push_str(" | DPMS=");
    body.push_str(if STATE.dpms_ok { "OK" } else { "OFF" });
    body.push_str(" | Hotkey conflicts=");
    body.push_usize(STATE.hotkeys_failed);
    body.push_str("\r\n\r\n");

    body.push_str("MONITORS / MÀN HÌNH (");
    body.push_usize(mons.len);
    body.push_str(": ");
    body.push_usize(land_n);
    body.push_str(" Ngang, ");
    body.push_usize(port_n);
    body.push_str(" Dọc):\r\n");
    let mut i = 0;
    while i < mons.len {
        let m = mons.items[i];
        let ori = m.orientation();
        body.push_str("  • MH #");
        body.push_usize(i + 1);
        if m.is_primary { body.push_str(" (Chính)"); }
        body.push_str(": ");
        body.push_str(ori.short_vi());
        body.push_str(" ");
        body.push_i32(m.work.width());
        body.push_str("x");
        body.push_i32(m.work.height());
        body.push_str(" → ");
        body.push_str(oriented_layout_label(ori, STATE.landscape_layout, STATE.portrait_layout));
        body.push_str("\r\n");
        i += 1;
    }

    body.push_str("\r\nMOUSE / CHUỘT (CHUẨN WINDOWS 11):\r\n");
    body.push_str("  • Kéo cửa sổ lên sát mép trên giữa màn hình (hoặc Shift+Kéo): Bung lưới Snap 0px\r\n");
    body.push_str("  • Kéo mép chung giữa 2 cửa sổ đã ghép: Tự resize đồng thời cả 2 (Ngang & Dọc)!\r\n\r\n");

    body.push_str("HOTKEYS / PHÍM TẮT:\r\n");
    body.push_str("  • Win + Z / Win + Alt + Z   : Mở Snap Flyout (bấm 1..4 hoặc click vùng)\r\n");
    body.push_str("  • Win + Alt + 1..4 / ← / →  : Khớp vùng 1–4 / Chuyển vùng trước-sau\r\n");
    body.push_str("  • Win + Alt + ↑ / Enter     : Đổi Layout (Ngang/Dọc) / Maximize\r\n");
    body.push_str("  • Win + Alt + Shift + ←/→   : Chuyển & khớp sang màn hình Trái / Phải\r\n");
    body.push_str("  • Win + Alt + ↓ / PgUp/PgDn : Nhảy nhanh màn hình kế tiếp / trước-sau\r\n");
    body.push_str("  • Win + Alt + G / S / T     : Nổi cả nhóm Snap / Hoán đổi 2 cửa sổ / Ghim Topmost\r\n");
    body.push_str("  • Win + Alt + Home / F1     : Khôi phục bố cục đa màn hình / Mở bảng này");

    let mut caption = [0u16; 64];
    encode_utf8_wide("AeroSnap11 v1.1.0-beta.1 — Hướng dẫn / Quick Help", &mut caption);
    MessageBoxW(null_mut(), body.as_ptr(), caption.as_ptr(), MB_OK | MB_ICONINFORMATION | MB_SETFOREGROUND);
    STATE.help_open = false;
}

unsafe fn open_guide_file_or_fallback(filename: &str) {
    let mut exe_path = [0u16; 520];
    let len = GetModuleFileNameW(null_mut(), exe_path.as_mut_ptr(), 500) as usize;
    if len > 0 && len < 500 {
        let mut slash = len;
        while slash > 0 {
            slash -= 1;
            if exe_path[slash] == b'\\' as u16 || exe_path[slash] == b'/' as u16 { break; }
        }
        let mut doc = WideBuf::<560>::new();
        let mut i = 0;
        while i <= slash && i < len { doc.push_u16(exe_path[i]); i += 1; }
        doc.push_str(filename);
        if GetFileAttributesW(doc.as_ptr()) != INVALID_FILE_ATTRIBUTES {
            let mut verb = [0u16; 8];
            encode_utf8_wide("open", &mut verb);
            let res = ShellExecuteW(null_mut(), verb.as_ptr(), doc.as_ptr(), null(), null(), SW_SHOWNORMAL) as usize;
            if res > 32 { return; }
        }
    }
    show_quick_help_dialog();
}

unsafe fn show_tray_menu(hwnd: HWND) {
    let menu = CreatePopupMenu();
    if menu.is_null() { return; }
    let mons = enumerate_monitors();
    let (land_n, port_n) = mons.orientation_counts();

    let mut hdr = WideBuf::<96>::new();
    hdr.push_str("AeroSnap11 v1.1.0-beta.1 — ");
    hdr.push_usize(mons.len);
    hdr.push_str(" MH (");
    hdr.push_usize(land_n);
    hdr.push_str(" Ngang, ");
    hdr.push_usize(port_n);
    hdr.push_str(" Dọc)");
    AppendMenuW(menu, MF_STRING | MF_GRAYED, 0, hdr.as_ptr());

    let show_count = if mons.len > 4 { 4 } else { mons.len };
    let mut m_idx = 0;
    while m_idx < show_count {
        let m = mons.items[m_idx];
        let ori = m.orientation();
        let mut line = WideBuf::<96>::new();
        line.push_str("  • MH #");
        line.push_usize(m_idx + 1);
        if m.is_primary { line.push_str(" (Chính)"); }
        line.push_str(": ");
        line.push_str(ori.short_vi());
        line.push_str(" ");
        line.push_i32(m.work.width());
        line.push_str("x");
        line.push_i32(m.work.height());
        AppendMenuW(menu, MF_STRING | MF_GRAYED, 0, line.as_ptr());
        m_idx += 1;
    }

    AppendMenuW(menu, MF_SEPARATOR, 0, null());

    let land_menu = CreatePopupMenu();
    if !land_menu.is_null() {
        let mut buf = [0u16; 80];
        let mut i = 0;
        while i < LayoutKind::ALL.len() {
            let layout = LayoutKind::ALL[i];
            let flags = MF_STRING | if layout == STATE.landscape_layout { MF_CHECKED } else { 0 };
            encode_utf8_wide(layout.label(), &mut buf);
            AppendMenuW(land_menu, flags, IDM_LAND_BASE + layout.index(), buf.as_ptr());
            i += 1;
        }
        let mut lbl = [0u16; 64];
        encode_utf8_wide("Layout Màn hình Ngang (Landscape)", &mut lbl);
        AppendMenuW(menu, MF_POPUP | MF_STRING, land_menu as usize, lbl.as_ptr());
    }

    let port_menu = CreatePopupMenu();
    if !port_menu.is_null() {
        let mut buf = [0u16; 80];
        let mut i = 0;
        while i < PortraitLayoutKind::ALL.len() {
            let layout = PortraitLayoutKind::ALL[i];
            let flags = MF_STRING | if layout == STATE.portrait_layout { MF_CHECKED } else { 0 };
            encode_utf8_wide(layout.label(), &mut buf);
            AppendMenuW(port_menu, flags, IDM_PORT_BASE + layout.index(), buf.as_ptr());
            i += 1;
        }
        let mut lbl = [0u16; 64];
        encode_utf8_wide("Layout Màn hình Dọc (Portrait)", &mut lbl);
        AppendMenuW(menu, MF_POPUP | MF_STRING, port_menu as usize, lbl.as_ptr());
    }

    AppendMenuW(menu, MF_SEPARATOR, 0, null());

    let mut buf = [0u16; 96];
    encode_utf8_wide("Kéo lên mép trên bung lưới Snap (Win11 22H2)", &mut buf);
    AppendMenuW(menu, MF_STRING | if STATE.top_edge_enabled { MF_CHECKED } else { 0 }, IDM_TOP_EDGE, buf.as_ptr());

    encode_utf8_wide("Kéo mép chung resize 2 cửa sổ đồng thời (Win11)", &mut buf);
    AppendMenuW(menu, MF_STRING | if STATE.split_resize_enabled { MF_CHECKED } else { 0 }, IDM_SPLIT_RESIZE, buf.as_ptr());

    encode_utf8_wide("Tự nhớ & khôi phục vị trí đa màn hình (Lock/DPMS/Sleep)", &mut buf);
    AppendMenuW(menu, MF_STRING | if STATE.auto_restore { MF_CHECKED } else { 0 }, IDM_AUTO_RESTORE, buf.as_ptr());

    encode_utf8_wide("Tự thu nhỏ cửa sổ màn hình phụ khi rút cáp (Win11)", &mut buf);
    AppendMenuW(menu, MF_STRING | if STATE.minimize_on_unplug { MF_CHECKED } else { 0 }, IDM_MIN_ON_UNPLUG, buf.as_ptr());

    let manual_cnt = (*core::ptr::addr_of!(MANUAL_SNAPSHOT)).len;
    let saved_cnt = if manual_cnt > 0 { manual_cnt } else { (*core::ptr::addr_of!(TOPOLOGY_BANK)).active_saved_window_count() };
    let mut rest_lbl = WideBuf::<96>::new();
    rest_lbl.push_str("Khôi phục vị trí đa màn hình ngay (Win+Alt+Home) [");
    rest_lbl.push_usize(saved_cnt);
    rest_lbl.push_str("]");
    AppendMenuW(menu, MF_STRING | if saved_cnt == 0 { MF_GRAYED } else { 0 }, IDM_RESTORE_NOW, rest_lbl.as_ptr());

    encode_utf8_wide("Lưu bố cục đa màn hình hiện tại (Slot riêng)", &mut buf);
    AppendMenuW(menu, MF_STRING, IDM_SAVE_NOW, buf.as_ptr());

    AppendMenuW(menu, MF_SEPARATOR, 0, null());

    encode_utf8_wide("Quick Help / Bảng phím tắt (Win+Alt+F1)", &mut buf);
    AppendMenuW(menu, MF_STRING, IDM_QUICK_HELP, buf.as_ptr());

    encode_utf8_wide("Hướng dẫn Tiếng Việt (HUONG-DAN-SU-DUNG.md)", &mut buf);
    AppendMenuW(menu, MF_STRING, IDM_OPEN_GUIDE_VI, buf.as_ptr());

    encode_utf8_wide("English User Guide (USER-GUIDE.md)", &mut buf);
    AppendMenuW(menu, MF_STRING, IDM_OPEN_GUIDE_EN, buf.as_ptr());

    AppendMenuW(menu, MF_SEPARATOR, 0, null());

    if is_system_installed() {
        encode_utf8_wide("Khởi động cùng Windows (System Task — Highest)", &mut buf);
        AppendMenuW(menu, MF_STRING | MF_CHECKED | MF_GRAYED, 0, buf.as_ptr());
    } else {
        let auto_flags = MF_STRING | if is_autostart_enabled() { MF_CHECKED } else { 0 };
        encode_utf8_wide("Khởi động cùng Windows (User Run)", &mut buf);
        AppendMenuW(menu, auto_flags, IDM_AUTOSTART, buf.as_ptr());
    }

    AppendMenuW(menu, MF_SEPARATOR, 0, null());

    encode_utf8_wide("Thoát AeroSnap11", &mut buf);
    AppendMenuW(menu, MF_STRING, IDM_EXIT, buf.as_ptr());

    let mut pt = POINT::default();
    GetCursorPos(&mut pt);
    SetForegroundWindow(hwnd);
    TrackPopupMenu(menu, TPM_RIGHTBUTTON, pt.x, pt.y, 0, hwnd, null());
    PostMessageW(hwnd, WM_NULL, 0, 0);
    DestroyMenu(menu);
}

unsafe fn flash_overlay_on_work(work: Rect, mon_num: usize) {
    let zones = compute_oriented_zones(work, STATE.landscape_layout, STATE.portrait_layout);
    show_overlay(work, mon_num, zones, -1, false);
    SetTimer(STATE.host_hwnd, TIMER_FLASH_HIDE, 950, null());
}

unsafe fn flash_overlay_for_orientation(preferred_ori: Orientation) {
    let mons = enumerate_monitors();
    if let Some(idx) = mons.find_first_with_orientation(preferred_ori) {
        flash_overlay_on_work(mons.items[idx].work, idx + 1);
        return;
    }
    let mut pt = POINT::default();
    GetCursorPos(&mut pt);
    if let Some(work) = monitor_work_area_from_point(pt) {
        let mon_num = monitor_number_for_work(work);
        flash_overlay_on_work(work, mon_num);
    }
}

unsafe fn snap_foreground_to_zone_index(idx: usize) {
    let hwnd = GetForegroundWindow();
    if !is_snappable_window(hwnd) { return; }
    let Some(work) = monitor_work_area_from_window(hwnd) else { return; };
    let zones = compute_oriented_zones(work, STATE.landscape_layout, STATE.portrait_layout);
    if idx < zones.len {
        snap_window_to_rect(hwnd, zones.items[idx]);
        capture_window_snapshot(false);
    }
}

unsafe fn step_foreground_zone(delta: isize) {
    let hwnd = GetForegroundWindow();
    if !is_snappable_window(hwnd) { return; }
    let Some(work) = monitor_work_area_from_window(hwnd) else { return; };
    let zones = compute_oriented_zones(work, STATE.landscape_layout, STATE.portrait_layout);
    if zones.len == 0 { return; }
    let mut wr = Rect::default();
    if GetWindowRect(hwnd, &mut wr) == 0 { return; }
    let cur = find_nearest_zone_index(zones.as_slice(), wr.center_x(), wr.center_y()) as isize;
    let len = zones.len as isize;
    let next = ((cur + delta) % len + len) % len;
    snap_window_to_rect(hwnd, zones.items[next as usize]);
    capture_window_snapshot(false);
}

unsafe fn move_foreground_to_monitor(delta: isize) {
    let hwnd = GetForegroundWindow();
    if !is_snappable_window(hwnd) { return; }
    let mons = enumerate_monitors();
    if mons.len <= 1 { return; }
    let Some(cur_work) = monitor_work_area_from_window(hwnd) else { return; };
    let Some(cur_mon_idx) = mons.find_by_work(cur_work) else { return; };
    let Some(dst_mon_idx) = mons.step_index(cur_mon_idx, delta) else { return; };
    let src_zones = compute_oriented_zones(cur_work, STATE.landscape_layout, STATE.portrait_layout);
    let mut wr = Rect::default();
    let src_zone_idx = if GetWindowRect(hwnd, &mut wr) != 0 && src_zones.len > 0 {
        find_nearest_zone_index(src_zones.as_slice(), wr.center_x(), wr.center_y())
    } else {
        0
    };
    let dst_work = mons.items[dst_mon_idx].work;
    let dst_zones = compute_oriented_zones(dst_work, STATE.landscape_layout, STATE.portrait_layout);
    if dst_zones.len == 0 { return; }
    let target_idx = clamp_zone_index(src_zone_idx, dst_zones.len);
    snap_window_to_rect(hwnd, dst_zones.items[target_idx]);
    capture_window_snapshot(false);
}

unsafe fn cycle_active_monitor_layout() {
    let hwnd = if STATE.flyout_active && !STATE.flyout_target.is_null() {
        STATE.flyout_target
    } else {
        GetForegroundWindow()
    };
    let work_opt = if is_snappable_window(hwnd) {
        monitor_work_area_from_window(hwnd)
    } else {
        let mut pt = POINT::default();
        GetCursorPos(&mut pt);
        monitor_work_area_from_point(pt)
    };
    let Some(work) = work_opt else { return; };
    let mon_num = monitor_number_for_work(work);
    match Orientation::from_rect(work) {
        Orientation::Landscape => {
            STATE.landscape_layout = STATE.landscape_layout.next();
            write_reg_dword("LayoutLandscape", STATE.landscape_layout.index() as DWORD);
        }
        Orientation::Portrait => {
            STATE.portrait_layout = STATE.portrait_layout.next();
            write_reg_dword("LayoutPortrait", STATE.portrait_layout.index() as DWORD);
        }
    }
    update_tray_tooltip();
    if STATE.flyout_active {
        let zones = compute_oriented_zones(work, STATE.landscape_layout, STATE.portrait_layout);
        show_overlay(work, mon_num, zones, 0, true);
    } else {
        flash_overlay_on_work(work, mon_num);
    }
}

unsafe fn toggle_foreground_maximize() {
    let hwnd = GetForegroundWindow();
    if !is_snappable_window(hwnd) { return; }
    if IsZoomed(hwnd) != 0 {
        ShowWindow(hwnd, SW_RESTORE);
    } else {
        ShowWindow(hwnd, SW_MAXIMIZE);
    }
    capture_window_snapshot(false);
}

unsafe extern "system" fn win_event_proc(
    _hook: HWINEVENTHOOK,
    event: DWORD,
    hwnd: HWND,
    _id_object: LONG,
    _id_child: LONG,
    _thread: DWORD,
    _time: DWORD,
) {
    let root = GetAncestor(hwnd, GA_ROOT);
    let target = if !root.is_null() { root } else { hwnd };

    if event == EVENT_SYSTEM_MOVESIZESTART {
        if !is_snappable_window(target) { return; }
        let Some((wr, vis)) = get_visible_rect(target) else { return; };
        STATE.dragging_hwnd = target;
        STATE.drag_init_mon = MonitorFromWindow(target, MONITOR_DEFAULTTONEAREST);
        STATE.drag_init_w = wr.width();
        STATE.drag_init_h = wr.height();
        STATE.drag_init_vis = vis;
        STATE.drag_release_ticks = 0;
        STATE.top_edge_armed = false;
        hide_splitter();
        capture_linked_neighbors(target);
        SetTimer(STATE.host_hwnd, TIMER_DRAG_POLL, 16, null());
    } else if event == EVENT_SYSTEM_MOVESIZEEND {
        let dragged = STATE.dragging_hwnd;
        STATE.dragging_hwnd = null_mut();
        STATE.drag_init_mon = null_mut();
        STATE.top_edge_armed = false;
        let snap_rect = if STATE.overlay_visible
            && !STATE.flyout_active
            && STATE.hovered_zone >= 0
            && (STATE.hovered_zone as usize) < STATE.overlay_zones.len
        {
            Some(STATE.overlay_zones.items[STATE.hovered_zone as usize])
        } else {
            None
        };
        KillTimer(STATE.host_hwnd, TIMER_DRAG_POLL);
        hide_overlay();
        if let Some(rect) = snap_rect {
            if !dragged.is_null() && dragged == target {
                snap_window_to_rect(dragged, rect);
                capture_window_snapshot(false);
            }
        } else if !dragged.is_null() && dragged == target {
            sync_linked_neighbors(dragged);
            capture_window_snapshot(false);
        }
        (*core::ptr::addr_of_mut!(LINKED_NEIGHBORS)).clear();
    }
}

unsafe extern "system" fn overlay_wnd_proc(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_ACTIVATE => {
            if STATE.flyout_active && (wparam & 0xFFFF) == 0 {
                hide_overlay();
            }
            return 0;
        }
        WM_MOUSEMOVE => {
            if STATE.flyout_active {
                let lx = (lparam & 0xFFFF) as i16 as i32;
                let ly = ((lparam >> 16) & 0xFFFF) as i16 as i32;
                let gx = STATE.overlay_work.left + lx;
                let gy = STATE.overlay_work.top + ly;
                let zones = STATE.overlay_zones;
                let hovered = match find_zone_at_point(zones.as_slice(), gx, gy) {
                    Some(idx) => idx as i32,
                    None => -1,
                };
                if hovered != STATE.hovered_zone {
                    STATE.hovered_zone = hovered;
                    InvalidateRect(hwnd, null(), 0);
                }
            }
            return 0;
        }
        WM_LBUTTONUP => {
            if STATE.flyout_active {
                let lx = (lparam & 0xFFFF) as i16 as i32;
                let ly = ((lparam >> 16) & 0xFFFF) as i16 as i32;
                let gx = STATE.overlay_work.left + lx;
                let gy = STATE.overlay_work.top + ly;
                let zones = STATE.overlay_zones;
                if let Some(idx) = find_zone_at_point(zones.as_slice(), gx, gy) {
                    commit_flyout_zone(idx);
                } else {
                    hide_overlay();
                }
            }
            return 0;
        }
        WM_KEYDOWN => {
            if STATE.flyout_active {
                match wparam as UINT {
                    VK_1 => commit_flyout_zone(0),
                    VK_2 => commit_flyout_zone(1),
                    VK_3 => commit_flyout_zone(2),
                    VK_4 => commit_flyout_zone(3),
                    VK_UP => cycle_active_monitor_layout(),
                    k if k == VK_ESCAPE as UINT => hide_overlay(),
                    _ => {}
                }
            }
            return 0;
        }
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = zeroed();
            let hdc = BeginPaint(hwnd, &mut ps);

            let work = STATE.overlay_work;
            let zones = STATE.overlay_zones;
            let hovered = STATE.hovered_zone;
            let ori = STATE.overlay_ori;
            let w = work.width();
            let h = work.height();

            let bg_brush = CreateSolidBrush(rgb(15, 23, 42));
            let client = Rect::new(0, 0, w, h);
            FillRect(hdc, &client, bg_brush);
            DeleteObject(bg_brush);

            let zone_brush = CreateSolidBrush(rgb(36, 56, 84));
            let hover_brush = CreateSolidBrush(rgb(0, 120, 215));
            let banner_brush = CreateSolidBrush(rgb(12, 20, 32));
            let border_pen = CreatePen(PS_SOLID, 3, rgb(120, 195, 255));
            let hover_pen = CreatePen(PS_SOLID, 4, rgb(255, 255, 255));
            let mut font_name = [0u16; 16];
            encode_utf8_wide("Segoe UI", &mut font_name);
            let mon_dpi = get_monitor_dpi(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST));
            let base_num = if w < 900 || h < 900 { 44 } else { 54 };
            let base_lbl = if w < 1200 { 16 } else { 19 };
            let num_font_size = scale_by_dpi(base_num, mon_dpi);
            let lbl_font_size = scale_by_dpi(base_lbl, mon_dpi);
            let font = CreateFontW(num_font_size, 0, 0, 0, 700, 0, 0, 0, 1, 0, 0, 5, 0, font_name.as_ptr());
            let label_font = CreateFontW(lbl_font_size, 0, 0, 0, 600, 0, 0, 0, 1, 0, 0, 5, 0, font_name.as_ptr());

            let old_font = SelectObject(hdc, font);
            SetBkMode(hdc, TRANSPARENT_BK);
            SetTextColor(hdc, rgb(255, 255, 255));

            let mut i = 0;
            while i < zones.len {
                let z = zones.items[i];
                let is_hover = hovered == (i as i32);
                let mut local = Rect::new(
                    (z.left - work.left) + 3,
                    (z.top - work.top) + 3,
                    (z.right - work.left) - 3,
                    (z.bottom - work.top) - 3,
                );
                let old_brush = SelectObject(hdc, if is_hover { hover_brush } else { zone_brush });
                let old_pen = SelectObject(hdc, if is_hover { hover_pen } else { border_pen });
                Rectangle(hdc, local.left, local.top, local.right, local.bottom);
                SelectObject(hdc, old_brush);
                SelectObject(hdc, old_pen);

                let digit = [b'1' as u16 + (i as u16), 0];
                DrawTextW(hdc, digit.as_ptr(), 1, &mut local, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
                i += 1;
            }

            let pad_x = if w > 780 { (w - 740) / 2 } else { 16 };
            let banner = Rect::new(pad_x, 12, w - pad_x, 50);
            let old_brush = SelectObject(hdc, banner_brush);
            let old_pen = SelectObject(hdc, border_pen);
            Rectangle(hdc, banner.left, banner.top, banner.right, banner.bottom);
            SelectObject(hdc, old_brush);
            SelectObject(hdc, old_pen);

            SelectObject(hdc, label_font);
            let mut lbl = WideBuf::<160>::new();
            lbl.push_str("MH #");
            lbl.push_usize(STATE.overlay_mon_num);
            lbl.push_str(" [");
            lbl.push_str(ori.short_vi());
            lbl.push_str(" ");
            lbl.push_i32(w);
            lbl.push_str("x");
            lbl.push_i32(h);
            lbl.push_str("] — ");
            lbl.push_str(oriented_layout_label(ori, STATE.landscape_layout, STATE.portrait_layout));
            if STATE.flyout_active {
                lbl.push_str("  [Bấm 1–4 / Click / ↑ đổi / Esc hủy]");
            }
            let mut text_rc = Rect::new(banner.left + 10, banner.top, banner.right - 10, banner.bottom);
            DrawTextW(hdc, lbl.as_ptr(), lbl.len() as i32, &mut text_rc, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);

            SelectObject(hdc, old_font);
            DeleteObject(font);
            DeleteObject(label_font);
            DeleteObject(border_pen);
            DeleteObject(hover_pen);
            DeleteObject(zone_brush);
            DeleteObject(hover_brush);
            DeleteObject(banner_brush);

            EndPaint(hwnd, &ps);
            return 0;
        }
        _ => {}
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

unsafe extern "system" fn host_wnd_proc(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if STATE.wm_taskbar_created != 0 && msg == STATE.wm_taskbar_created {
        add_tray_icon();
        return 0;
    }
    match msg {
        WM_WTSSESSION_CHANGE => {
            if wparam == WTS_SESSION_LOCK {
                capture_window_snapshot(false);
                STATE.session_locked = true;
            } else if wparam == WTS_SESSION_UNLOCK {
                STATE.session_locked = false;
                STATE.display_off = false;
                STATE.suspended = false;
                arm_restore_watcher();
            }
            return 0;
        }
        WM_POWERBROADCAST => {
            if wparam == PBT_APMSUSPEND {
                capture_window_snapshot(false);
                STATE.suspended = true;
            } else if wparam == PBT_APMRESUMEAUTOMATIC || wparam == PBT_APMRESUMESUSPEND {
                STATE.suspended = false;
                arm_restore_watcher();
            } else if wparam == PBT_POWERSETTINGCHANGE && lparam != 0 {
                let setting = &*(lparam as *const POWERBROADCAST_SETTING);
                let is_disp_guid = setting.power_setting == GUID_CONSOLE_DISPLAY_STATE
                    || setting.power_setting == GUID_MONITOR_POWER_ON;
                if is_disp_guid && setting.data_length >= 4 {
                    let st = u32::from_ne_bytes(setting.data);
                    if st == 0 {
                        capture_window_snapshot(false);
                        STATE.display_off = true;
                    } else if st == 1 {
                        let was_off = STATE.display_off;
                        STATE.display_off = false;
                        if was_off && !STATE.session_locked {
                            arm_restore_watcher();
                        }
                    }
                }
            }
            return 1;
        }
        WM_DISPLAYCHANGE => {
            hide_overlay();
            hide_splitter();
            update_tray_tooltip();
            let mons = enumerate_monitors();
            let prev_cnt = STATE.last_mon_count;
            STATE.last_mon_count = mons.len;
            let bank = &*core::ptr::addr_of!(TOPOLOGY_BANK);
            let has_exact_saved = mons.len >= 2
                && bank.find_for_topology(mons.topology_signature(), mons.len).is_some();
            if mons.len < prev_cnt {
                STATE.monitors_dropped = true;
                if mons.len >= 1 {
                    minimize_windows_from_missing_monitors(&mons);
                }
            } else if STATE.auto_restore
                && has_exact_saved
                && (mons.len > prev_cnt || STATE.monitors_dropped || STATE.restore_pending)
            {
                arm_restore_watcher();
            }
            return 0;
        }
        WM_TIMER => {
            if wparam == TIMER_DRAG_POLL {
                let lbtn_down = (GetAsyncKeyState(VK_LBUTTON) as u16 & 0x8000) != 0;
                if STATE.dragging_hwnd.is_null() || IsWindow(STATE.dragging_hwnd) == 0 {
                    STATE.dragging_hwnd = null_mut();
                    STATE.drag_init_mon = null_mut();
                    STATE.top_edge_armed = false;
                    STATE.drag_release_ticks = 0;
                    (*core::ptr::addr_of_mut!(LINKED_NEIGHBORS)).clear();
                    KillTimer(hwnd, TIMER_DRAG_POLL);
                    hide_overlay();
                    return 0;
                }
                if !lbtn_down {
                    // Wait 4 ticks (~64ms) for EVENT_SYSTEM_MOVESIZEEND to arrive cleanly (fixes DragFullWindows=0 race!)
                    STATE.drag_release_ticks += 1;
                    if STATE.drag_release_ticks >= 4 {
                        let dragged = STATE.dragging_hwnd;
                        sync_linked_neighbors(dragged);
                        STATE.dragging_hwnd = null_mut();
                        STATE.drag_init_mon = null_mut();
                        STATE.top_edge_armed = false;
                        STATE.drag_release_ticks = 0;
                        (*core::ptr::addr_of_mut!(LINKED_NEIGHBORS)).clear();
                        KillTimer(hwnd, TIMER_DRAG_POLL);
                        hide_overlay();
                        capture_window_snapshot(false);
                    }
                    return 0;
                }
                STATE.drag_release_ticks = 0;
                let cur_mon = MonitorFromWindow(STATE.dragging_hwnd, MONITOR_DEFAULTTONEAREST);
                let mut cur_wr = Rect::default();
                if GetWindowRect(STATE.dragging_hwnd, &mut cur_wr) != 0 {
                    if cur_mon != STATE.drag_init_mon {
                        STATE.drag_init_mon = cur_mon;
                        STATE.drag_init_w = cur_wr.width();
                        STATE.drag_init_h = cur_wr.height();
                        (*core::ptr::addr_of_mut!(LINKED_NEIGHBORS)).clear();
                    } else if cur_wr.width() != STATE.drag_init_w || cur_wr.height() != STATE.drag_init_h {
                        hide_overlay();
                        sync_linked_neighbors(STATE.dragging_hwnd);
                        return 0;
                    }
                }

                // Allow Esc to cancel an armed Top-Edge overlay anytime
                if (GetAsyncKeyState(VK_ESCAPE) as u16 & 0x8000) != 0 {
                    STATE.top_edge_armed = false;
                    hide_overlay();
                    return 0;
                }

                let mut pt = POINT::default();
                GetCursorPos(&mut pt);
                let Some(work) = monitor_work_area_from_point(pt) else { return 0; };
                let shift_down = (GetAsyncKeyState(VK_SHIFT) as u16 & 0x8000) != 0;

                if STATE.top_edge_enabled && is_top_edge_snap_trigger(pt.x, pt.y, work) {
                    STATE.top_edge_armed = true;
                }

                if !shift_down && !STATE.top_edge_armed {
                    hide_overlay();
                    return 0;
                }

                let zones = compute_oriented_zones(work, STATE.landscape_layout, STATE.portrait_layout);
                let hovered = match find_zone_at_point(zones.as_slice(), pt.x, pt.y) {
                    Some(idx) => idx as i32,
                    None => -1,
                };
                if !STATE.overlay_visible || STATE.overlay_work != work || STATE.hovered_zone != hovered {
                    let mon_num = monitor_number_for_work(work);
                    show_overlay(work, mon_num, zones, hovered, false);
                }
                return 0;
            } else if wparam == TIMER_FLASH_HIDE {
                KillTimer(hwnd, TIMER_FLASH_HIDE);
                if !STATE.flyout_active {
                    hide_overlay();
                }
                return 0;
            } else if wparam == TIMER_SNAPSHOT_POLL {
                capture_window_snapshot(false);
                return 0;
            } else if wparam == TIMER_SEAM_HOVER {
                poll_seam_hover();
                return 0;
            } else if wparam == TIMER_RESTORE_CHECK {
                if STATE.session_locked || STATE.display_off || STATE.suspended {
                    return 0;
                }
                // Never overwrite user's active manual drag/splitter operation!
                if !STATE.dragging_hwnd.is_null() || STATE.splitter_dragging {
                    KillTimer(hwnd, TIMER_RESTORE_CHECK);
                    STATE.restore_pending = false;
                    return 0;
                }
                STATE.restore_attempts += 1;
                let mons = enumerate_monitors();
                let sig = mons.topology_signature();
                let bank = &*core::ptr::addr_of!(TOPOLOGY_BANK);
                if mons.len >= 2 && bank.find_for_topology(sig, mons.len).is_some() {
                    if sig == STATE.restore_last_sig {
                        STATE.restore_settled_passes += 1;
                    } else {
                        STATE.restore_last_sig = sig;
                        STATE.restore_settled_passes = 1;
                    }
                    // Require 2 consecutive ticks with IDENTICAL topology signature, then restore once cleanly
                    if STATE.restore_settled_passes >= 2 {
                        restore_saved_window_snapshot(false);
                        KillTimer(hwnd, TIMER_RESTORE_CHECK);
                        STATE.restore_pending = false;
                        STATE.monitors_dropped = false;
                    }
                } else {
                    STATE.restore_last_sig = 0;
                    STATE.restore_settled_passes = 0;
                    if STATE.restore_attempts >= 24 {
                        KillTimer(hwnd, TIMER_RESTORE_CHECK);
                        STATE.restore_pending = false;
                    }
                }
                return 0;
            }
        }
        WM_HOTKEY => {
            match wparam as i32 {
                HK_ZONE_1 => snap_foreground_to_zone_index(0),
                HK_ZONE_2 => snap_foreground_to_zone_index(1),
                HK_ZONE_3 => snap_foreground_to_zone_index(2),
                HK_ZONE_4 => snap_foreground_to_zone_index(3),
                HK_PREV_ZONE => step_foreground_zone(-1),
                HK_NEXT_ZONE => step_foreground_zone(1),
                HK_MAXIMIZE => toggle_foreground_maximize(),
                HK_CYCLE_LAYOUT => cycle_active_monitor_layout(),
                HK_PREV_MON | HK_PREV_MON_PGUP => move_foreground_to_monitor(-1),
                HK_NEXT_MON | HK_NEXT_MON_PGDN | HK_NEXT_MON_DOWN => move_foreground_to_monitor(1),
                HK_RESTORE_LAYOUT => restore_saved_window_snapshot(true),
                HK_FLYOUT_WIN_Z | HK_FLYOUT_ALT_Z => open_interactive_flyout(),
                HK_GROUP_RAISE => raise_active_snap_group(),
                HK_SWAP_WINDOW => swap_active_with_adjacent_window(),
                HK_PIN_TOPMOST => toggle_foreground_always_on_top(),
                HK_HELP => show_quick_help_dialog(),
                _ => {}
            }
            return 0;
        }
        WM_TRAYICON => {
            let ev = (lparam & 0xFFFF) as UINT;
            if ev == WM_RBUTTONUP || ev == WM_LBUTTONUP {
                show_tray_menu(hwnd);
            }
            return 0;
        }
        WM_COMMAND => {
            let id = wparam & 0xFFFF;
            if id >= IDM_LAND_BASE && id < IDM_LAND_BASE + LayoutKind::ALL.len() {
                STATE.landscape_layout = LayoutKind::from_index(id - IDM_LAND_BASE);
                write_reg_dword("LayoutLandscape", STATE.landscape_layout.index() as DWORD);
                update_tray_tooltip();
                flash_overlay_for_orientation(Orientation::Landscape);
            } else if id >= IDM_PORT_BASE && id < IDM_PORT_BASE + PortraitLayoutKind::ALL.len() {
                STATE.portrait_layout = PortraitLayoutKind::from_index(id - IDM_PORT_BASE);
                write_reg_dword("LayoutPortrait", STATE.portrait_layout.index() as DWORD);
                update_tray_tooltip();
                flash_overlay_for_orientation(Orientation::Portrait);
            } else if id == IDM_TOP_EDGE {
                STATE.top_edge_enabled = !STATE.top_edge_enabled;
                save_bool_pref("TopEdgeSnap", STATE.top_edge_enabled);
            } else if id == IDM_SPLIT_RESIZE {
                STATE.split_resize_enabled = !STATE.split_resize_enabled;
                save_bool_pref("SplitResize", STATE.split_resize_enabled);
            } else if id == IDM_AUTO_RESTORE {
                STATE.auto_restore = !STATE.auto_restore;
                save_bool_pref("AutoRestore", STATE.auto_restore);
            } else if id == IDM_MIN_ON_UNPLUG {
                STATE.minimize_on_unplug = !STATE.minimize_on_unplug;
                save_bool_pref("MinimizeOnUnplug", STATE.minimize_on_unplug);
            } else if id == IDM_RESTORE_NOW {
                restore_saved_window_snapshot(true);
            } else if id == IDM_SAVE_NOW {
                capture_window_snapshot(true);
            } else if id == IDM_QUICK_HELP {
                show_quick_help_dialog();
            } else if id == IDM_OPEN_GUIDE_VI {
                open_guide_file_or_fallback("HUONG-DAN-SU-DUNG.md");
            } else if id == IDM_OPEN_GUIDE_EN {
                open_guide_file_or_fallback("USER-GUIDE.md");
            } else if id == IDM_AUTOSTART {
                let cur = is_autostart_enabled();
                set_autostart(!cur);
            } else if id == IDM_EXIT {
                DestroyWindow(hwnd);
            }
            return 0;
        }
        WM_DESTROY => {
            let mut nid: NOTIFYICONDATAW = zeroed();
            nid.cb_size = size_of::<NOTIFYICONDATAW>() as DWORD;
            nid.hwnd = hwnd;
            nid.u_id = 1;
            Shell_NotifyIconW(NIM_DELETE, &mut nid);
            PostQuitMessage(0);
            return 0;
        }
        _ => {}
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

#[no_mangle]
pub unsafe extern "system" fn mainCRTStartup() -> ! {
    STATE.get_dpi_for_mon = enable_dpi_awareness();

    let mut mname = [0u16; 48];
    encode_utf8_wide("Local\\AeroSnap11_Rust_SingleInstance", &mut mname);
    let mutex = CreateMutexW(null(), 1, mname.as_ptr());
    if mutex.is_null() || GetLastError() == ERROR_ALREADY_EXISTS {
        if !mutex.is_null() { CloseHandle(mutex); }
        ExitProcess(0);
    }

    let hinst = GetModuleHandleW(null());

    let mut host_cls = [0u16; 24];
    encode_utf8_wide("AeroSnap11_Host", &mut host_cls);
    let mut host_wc: WNDCLASSEXW = zeroed();
    host_wc.cb_size = size_of::<WNDCLASSEXW>() as UINT;
    host_wc.lpfn_wnd_proc = Some(host_wnd_proc);
    host_wc.h_instance = hinst;
    host_wc.lpsz_class_name = host_cls.as_ptr();
    RegisterClassExW(&host_wc);

    let mut ov_cls = [0u16; 24];
    encode_utf8_wide("AeroSnap11_Overlay", &mut ov_cls);
    let mut ov_wc: WNDCLASSEXW = zeroed();
    ov_wc.cb_size = size_of::<WNDCLASSEXW>() as UINT;
    ov_wc.lpfn_wnd_proc = Some(overlay_wnd_proc);
    ov_wc.h_instance = hinst;
    ov_wc.lpsz_class_name = ov_cls.as_ptr();
    RegisterClassExW(&ov_wc);

    let mut sp_cls = [0u16; 24];
    encode_utf8_wide("AeroSnap11_Splitter", &mut sp_cls);
    let mut sp_wc: WNDCLASSEXW = zeroed();
    sp_wc.cb_size = size_of::<WNDCLASSEXW>() as UINT;
    sp_wc.lpfn_wnd_proc = Some(splitter_wnd_proc);
    sp_wc.h_instance = hinst;
    sp_wc.lpsz_class_name = sp_cls.as_ptr();
    RegisterClassExW(&sp_wc);

    let mut title = [0u16; 24];
    encode_utf8_wide("AeroSnap11", &mut title);
    let host_hwnd = CreateWindowExW(
        0, host_cls.as_ptr(), title.as_ptr(), 0,
        0, 0, 0, 0, null_mut(), null_mut(), hinst, null_mut(),
    );
    let overlay_hwnd = CreateWindowExW(
        WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
        ov_cls.as_ptr(), title.as_ptr(), WS_POPUP,
        0, 0, 100, 100, null_mut(), null_mut(), hinst, null_mut(),
    );
    SetLayeredWindowAttributes(overlay_hwnd, 0, 180, LWA_ALPHA);
    let splitter_hwnd = CreateWindowExW(
        WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
        sp_cls.as_ptr(), title.as_ptr(), WS_POPUP,
        0, 0, 14, 112, null_mut(), null_mut(), hinst, null_mut(),
    );

    let mut tb_msg = [0u16; 20];
    encode_utf8_wide("TaskbarCreated", &mut tb_msg);
    STATE.wm_taskbar_created = RegisterWindowMessageW(tb_msg.as_ptr());
    STATE.host_hwnd = host_hwnd;
    STATE.overlay_hwnd = overlay_hwnd;
    STATE.splitter_hwnd = splitter_hwnd;
    STATE.tray_icon = create_tray_grid_icon();
    STATE.dwm_get_attr = load_dwm_function();
    let (land, port) = load_saved_layouts();
    STATE.landscape_layout = land;
    STATE.portrait_layout = port;
    STATE.top_edge_enabled = load_bool_pref("TopEdgeSnap", true);
    STATE.split_resize_enabled = load_bool_pref("SplitResize", true);
    STATE.auto_restore = load_bool_pref("AutoRestore", true);
    STATE.minimize_on_unplug = load_bool_pref("MinimizeOnUnplug", true);
    STATE.last_mon_count = enumerate_monitors().len;
    let (wts_ok, wts_unreg) = register_session_lock_notifications(host_hwnd);
    STATE.wts_ok = wts_ok;
    STATE.wts_unregister = wts_unreg;
    let (pwr_h, pwr_h7, pwr_u) = register_display_power_notifications(host_hwnd);
    STATE.pwr_handle = pwr_h;
    STATE.pwr_handle_win7 = pwr_h7;
    STATE.pwr_unregister = pwr_u;
    STATE.dpms_ok = !pwr_h.is_null() || !pwr_h7.is_null();

    add_tray_icon();
    capture_window_snapshot(false);
    SetTimer(host_hwnd, TIMER_SNAPSHOT_POLL, 2500, null());
    SetTimer(host_hwnd, TIMER_SEAM_HOVER, 80, null());

    let mods = MOD_WIN | MOD_ALT | MOD_NOREPEAT;
    let mods_shift = MOD_WIN | MOD_ALT | MOD_SHIFT | MOD_NOREPEAT;
    let hotkeys: [(i32, UINT, UINT); 20] = [
        (HK_ZONE_1, mods, VK_1),
        (HK_ZONE_2, mods, VK_2),
        (HK_ZONE_3, mods, VK_3),
        (HK_ZONE_4, mods, VK_4),
        (HK_PREV_ZONE, mods, VK_LEFT),
        (HK_NEXT_ZONE, mods, VK_RIGHT),
        (HK_CYCLE_LAYOUT, mods, VK_UP),
        (HK_MAXIMIZE, mods, VK_RETURN),
        (HK_PREV_MON, mods_shift, VK_LEFT),
        (HK_NEXT_MON, mods_shift, VK_RIGHT),
        (HK_PREV_MON_PGUP, mods, VK_PRIOR),
        (HK_NEXT_MON_PGDN, mods, VK_NEXT),
        (HK_NEXT_MON_DOWN, mods, VK_DOWN),
        (HK_RESTORE_LAYOUT, mods, VK_HOME),
        (HK_FLYOUT_WIN_Z, MOD_WIN | MOD_NOREPEAT, VK_Z),
        (HK_FLYOUT_ALT_Z, mods, VK_Z),
        (HK_GROUP_RAISE, mods, VK_G),
        (HK_SWAP_WINDOW, mods, VK_S),
        (HK_PIN_TOPMOST, mods, VK_T),
        (HK_HELP, mods, VK_F1),
    ];
    let mut hk_fail = 0usize;
    let mut hi = 0;
    while hi < hotkeys.len() {
        let (id, m, vk) = hotkeys[hi];
        if RegisterHotKey(host_hwnd, id, m, vk) == 0 {
            hk_fail += 1;
        }
        hi += 1;
    }
    STATE.hotkeys_failed = hk_fail;

    let hook = SetWinEventHook(
        EVENT_SYSTEM_MOVESIZESTART, EVENT_SYSTEM_MOVESIZEEND, null_mut(),
        win_event_proc, 0, 0, WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
    );
    STATE.hook_ok = !hook.is_null();

    let mut msg: MSG = zeroed();
    while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
        TranslateMessage(&msg);
        DispatchMessageW(&msg);
    }

    if !hook.is_null() { UnhookWinEvent(hook); }
    KillTimer(host_hwnd, TIMER_SNAPSHOT_POLL);
    KillTimer(host_hwnd, TIMER_RESTORE_CHECK);
    KillTimer(host_hwnd, TIMER_SEAM_HOVER);
    if let Some(unreg_p) = STATE.pwr_unregister {
        if !STATE.pwr_handle.is_null() { unreg_p(STATE.pwr_handle); }
        if !STATE.pwr_handle_win7.is_null() { unreg_p(STATE.pwr_handle_win7); }
    }
    if let Some(unreg) = STATE.wts_unregister { unreg(host_hwnd); }
    for hk in [
        HK_ZONE_1, HK_ZONE_2, HK_ZONE_3, HK_ZONE_4,
        HK_PREV_ZONE, HK_NEXT_ZONE, HK_CYCLE_LAYOUT, HK_MAXIMIZE,
        HK_PREV_MON, HK_NEXT_MON, HK_PREV_MON_PGUP, HK_NEXT_MON_PGDN, HK_NEXT_MON_DOWN,
        HK_RESTORE_LAYOUT, HK_FLYOUT_WIN_Z, HK_FLYOUT_ALT_Z,
        HK_GROUP_RAISE, HK_SWAP_WINDOW, HK_PIN_TOPMOST, HK_HELP,
    ] {
        UnregisterHotKey(host_hwnd, hk);
    }
    if !overlay_hwnd.is_null() { DestroyWindow(overlay_hwnd); }
    if !splitter_hwnd.is_null() { DestroyWindow(splitter_hwnd); }
    if !STATE.tray_icon.is_null() { DestroyIcon(STATE.tray_icon); }
    CloseHandle(mutex);
    ExitProcess(0);
}
