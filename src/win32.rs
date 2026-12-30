use std::ffi::c_void;
use std::mem;
use std::ptr;
use std::sync::atomic::Ordering;

use crate::state::{APP_TITLE, DPI_VALUE};

pub type HANDLE = *mut c_void;
pub type HWND = *mut c_void;
pub type HINSTANCE = *mut c_void;
pub type HICON = *mut c_void;
pub type HCURSOR = *mut c_void;
pub type HBRUSH = *mut c_void;
pub type HMENU = *mut c_void;
pub type HFONT = *mut c_void;
pub type HDC = *mut c_void;
pub type HKEY = *mut c_void;
pub type HMONITOR = *mut c_void;
pub type WPARAM = usize;
pub type LPARAM = isize;
pub type LRESULT = isize;

#[repr(C)]
pub struct WNDCLASSW {
    pub style: u32,
    pub lpfn_wnd_proc: Option<unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT>,
    pub cb_cls_extra: i32,
    pub cb_wnd_extra: i32,
    pub h_instance: HINSTANCE,
    pub h_icon: HICON,
    pub h_cursor: HCURSOR,
    pub hbr_background: HBRUSH,
    pub lpsz_menu_name: *const u16,
    pub lpsz_class_name: *const u16,
}

#[repr(C)]
pub struct POINT {
    pub x: i32,
    pub y: i32,
}

#[repr(C)]
pub struct RECT {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[repr(C)]
pub struct MSG {
    pub hwnd: HWND,
    pub message: u32,
    pub w_param: WPARAM,
    pub l_param: LPARAM,
    pub time: u32,
    pub pt: POINT,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SYSTEMTIME {
    pub w_year: u16,
    pub w_month: u16,
    pub w_day_of_week: u16,
    pub w_day: u16,
    pub w_hour: u16,
    pub w_minute: u16,
    pub w_second: u16,
    pub w_milliseconds: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FILETIME {
    pub dw_low_date_time: u32,
    pub dw_high_date_time: u32,
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct GUID {
    pub data1: u32,
    pub data2: u16,
    pub data3: u16,
    pub data4: [u8; 8],
}

#[repr(C)]
pub struct NOTIFYICONDATAW {
    pub cb_size: u32,
    pub h_wnd: HWND,
    pub u_id: u32,
    pub u_flags: u32,
    pub u_callback_message: u32,
    pub h_icon: HICON,
    pub sz_tip: [u16; 128],
    pub dw_state: u32,
    pub dw_state_mask: u32,
    pub sz_info: [u16; 256],
    pub u_timeout_or_version: u32,
    pub sz_info_title: [u16; 64],
    pub dw_info_flags: u32,
    pub guid_item: GUID,
    pub h_balloon_icon: HICON,
}

#[repr(C)]
pub struct LUID {
    pub low_part: u32,
    pub high_part: i32,
}

#[repr(C)]
pub struct LUID_AND_ATTRIBUTES {
    pub luid: LUID,
    pub attributes: u32,
}

#[repr(C)]
pub struct TOKEN_PRIVILEGES {
    pub privilege_count: u32,
    pub privileges: [LUID_AND_ATTRIBUTES; 1],
}

#[repr(C)]
pub struct REASON_CONTEXT {
    pub version: u32,
    pub flags: u32,
    pub simple_reason_string: *const u16,
}

#[repr(C)]
pub struct LASTINPUTINFO {
    pub cb_size: u32,
    pub dw_time: u32,
}

#[repr(C)]
pub struct PHYSICAL_MONITOR {
    pub h_physical_monitor: HANDLE,
    pub sz_physical_monitor_description: [u16; 128],
}

#[repr(C)]
#[allow(dead_code)]
pub struct SYSTEM_POWER_STATUS {
    pub ac_line_status: u8,
    pub battery_flag: u8,
    pub battery_life_percent: u8,
    pub system_status_flag: u8,
    pub battery_life_time: u32,
    pub battery_full_life_time: u32,
}

// COM 与电源 GUID
pub const GUID_NULL: GUID = GUID {
    data1: 0,
    data2: 0,
    data3: 0,
    data4: [0; 8],
};
pub const CLSID_MMDEVICE_ENUMERATOR: GUID = GUID {
    data1: 0xBCDE_0395,
    data2: 0xE52F,
    data3: 0x467C,
    data4: [0x8E, 0x3D, 0xC4, 0x57, 0x92, 0x91, 0x69, 0x2E],
};
pub const IID_IMMDEVICE_ENUMERATOR: GUID = GUID {
    data1: 0xA956_64D2,
    data2: 0x9614,
    data3: 0x4F35,
    data4: [0xA7, 0x46, 0xDE, 0x8D, 0xB6, 0x36, 0x17, 0xE6],
};
pub const IID_IAUDIO_ENDPOINT_VOLUME: GUID = GUID {
    data1: 0x5CDF_2C82,
    data2: 0x841E,
    data3: 0x4546,
    data4: [0x97, 0x22, 0x0C, 0xF7, 0x40, 0x78, 0x22, 0x9A],
};
pub const GUID_CONSOLE_DISPLAY_STATE: GUID = GUID {
    data1: 0x6FE6_9556,
    data2: 0x704A,
    data3: 0x47A0,
    data4: [0x8F, 0x24, 0xC2, 0x8D, 0x93, 0x6F, 0xDA, 0x47],
};
pub const GUID_VIDEO_SUBGROUP: GUID = GUID {
    data1: 0x7516_B95F,
    data2: 0xF776,
    data3: 0x4464,
    data4: [0x8C, 0x53, 0x06, 0x16, 0x7F, 0x40, 0xCC, 0x99],
};
pub const GUID_VIDEO_POWERDOWN_TIMEOUT: GUID = GUID {
    data1: 0x3C0B_C021,
    data2: 0xC8A8,
    data3: 0x4E07,
    data4: [0xA9, 0x73, 0x6B, 0x14, 0xCB, 0xCB, 0x2B, 0x7E],
};
pub const GUID_SLEEP_SUBGROUP: GUID = GUID {
    data1: 0x238C_9FA8,
    data2: 0x0AAD,
    data3: 0x41ED,
    data4: [0x83, 0xF4, 0x97, 0xBE, 0x24, 0x2C, 0x8F, 0x20],
};
pub const GUID_STANDBY_TIMEOUT: GUID = GUID {
    data1: 0x29F6_C1DB,
    data2: 0x86DA,
    data3: 0x48C5,
    data4: [0x9F, 0xDB, 0xF2, 0xB6, 0x7B, 0x1F, 0x44, 0xDA],
};
pub const GUID_HIBERNATE_TIMEOUT: GUID = GUID {
    data1: 0x9D78_15A6,
    data2: 0x7EE4,
    data3: 0x497E,
    data4: [0x88, 0x88, 0x51, 0x5A, 0x05, 0xF0, 0x23, 0x64],
};

// 注册表常量
pub const HKEY_CURRENT_USER: HKEY = 0x8000_0001usize as HKEY;
pub const KEY_READ: u32 = 0x0002_0019;
pub const KEY_WRITE: u32 = 0x0002_0006;
pub const REG_OPTION_NON_VOLATILE: u32 = 0x0000_0000;
pub const REG_SZ: u32 = 1;
pub const REG_DWORD: u32 = 4;

// DDC/CI VCP 电源控制常量（MCCS 标准）
pub const VCP_POWER_MODE: u8 = 0xD6;
pub const VCP_POWER_ON: u32 = 0x01;

// COM 与音频常量
pub const COINIT_APARTMENTTHREADED: u32 = 0x2;
pub const CLSCTX_INPROC_SERVER: u32 = 0x1;
pub const CLSCTX_ALL: u32 = 0x17;
pub const E_RENDER: u32 = 0;
pub const E_CONSOLE: u32 = 0;
pub const DEVICE_STATE_ACTIVE: u32 = 0x0000_0001;
pub const HRESULT_ERROR_NOT_FOUND: i32 = 0x8007_0490u32 as i32;
pub const MAX_UNMUTE_RETRIES: u32 = 20;
pub const UNMUTE_RETRY_MS: u32 = 1000;

// 电源与关机常量
pub const ES_SYSTEM_REQUIRED: u32 = 0x0000_0001;
pub const ES_CONTINUOUS: u32 = 0x8000_0000;
pub const POWER_REQUEST_CONTEXT_VERSION: u32 = 0;
pub const POWER_REQUEST_CONTEXT_SIMPLE_STRING: u32 = 0x0000_0001;
pub const POWER_REQUEST_SYSTEM_REQUIRED: i32 = 1;
pub const INVALID_HANDLE_VALUE: HANDLE = -1isize as HANDLE;

pub const DEVICE_NOTIFY_WINDOW_HANDLE: u32 = 0x0000_0000;
pub const PBT_APMRESUMESUSPEND: WPARAM = 0x0007;
pub const PBT_APMPOWERSTATUSCHANGE: WPARAM = 0x000A;
pub const PBT_APMRESUMEAUTOMATIC: WPARAM = 0x0012;
pub const PBT_POWERSETTINGCHANGE: WPARAM = 0x8013;

pub const TOKEN_QUERY: u32 = 0x0008;
pub const TOKEN_ADJUST_PRIVILEGES: u32 = 0x0020;
pub const SE_PRIVILEGE_ENABLED: u32 = 0x0000_0002;
pub const EWX_POWEROFF: u32 = 0x0000_0008;
pub const EWX_FORCEIFHUNG: u32 = 0x0000_0010;
pub const SHTDN_REASON_MAJOR_OTHER: u32 = 0x0000_0000;
pub const SHTDN_REASON_MINOR_OTHER: u32 = 0x0000_0000;
pub const SHTDN_REASON_FLAG_PLANNED: u32 = 0x8000_0000;

pub const ERROR_SUCCESS: u32 = 0;
pub const ERROR_ALREADY_EXISTS: u32 = 183;
pub const ASFW_ANY: u32 = 0xFFFF_FFFF;
pub const TICKS_PER_SEC: u64 = 10_000_000;
pub const TICKS_PER_DAY: u64 = 86_400 * TICKS_PER_SEC;
pub const OVERDUE_CANCEL_SECS: u64 = 300;
pub const MAX_COUNTDOWN_MINS: u64 = 720 * 60;
pub const MAX_TIMEOUT_MINS: u32 = 43_200; // 最长 30 天

// 窗口与控件样式
pub const WS_EX_CLIENTEDGE: u32 = 0x0000_0200;
pub const WS_OVERLAPPED: u32 = 0x0000_0000;
pub const WS_CAPTION: u32 = 0x00C0_0000;
pub const WS_SYSMENU: u32 = 0x0008_0000;
pub const WS_MINIMIZEBOX: u32 = 0x0002_0000;
pub const WS_GROUP: u32 = 0x0002_0000;
pub const WS_CHILD: u32 = 0x4000_0000;
pub const WS_VISIBLE: u32 = 0x1000_0000;
pub const WS_TABSTOP: u32 = 0x0001_0000;
pub const BS_PUSHBUTTON: u32 = 0x0000_0000;
pub const BS_AUTOCHECKBOX: u32 = 0x0000_0003;
pub const BS_GROUPBOX: u32 = 0x0000_0007;
pub const BS_AUTORADIOBUTTON: u32 = 0x0000_0009;
pub const SS_LEFT: u32 = 0x0000_0000;
pub const SS_CENTER: u32 = 0x0000_0001;
pub const SS_ETCHEDHORZ: u32 = 0x0000_0010;
pub const ES_CENTER: u32 = 0x0001;
pub const ES_NUMBER: u32 = 0x2000;
pub const EM_SETLIMITTEXT: u32 = 0x00C5;

// 窗口消息
pub const WM_NULL: u32 = 0x0000;
pub const WM_CREATE: u32 = 0x0001;
pub const WM_DESTROY: u32 = 0x0002;
pub const WM_SIZE: u32 = 0x0005;
pub const WM_QUERYENDSESSION: u32 = 0x0011;
pub const WM_ENDSESSION: u32 = 0x0016;
pub const WM_SETFONT: u32 = 0x0030;
pub const WM_SETICON: u32 = 0x0080;
pub const WM_SYSKEYDOWN: u32 = 0x0104;
pub const WM_SYSKEYUP: u32 = 0x0105;
pub const WM_SYSCHAR: u32 = 0x0106;
pub const WM_COMMAND: u32 = 0x0111;
pub const WM_SYSCOMMAND: u32 = 0x0112;
pub const WM_TIMER: u32 = 0x0113;
pub const WM_CTLCOLORSTATIC: u32 = 0x0138;
pub const WM_LBUTTONUP: u32 = 0x0202;
pub const WM_RBUTTONUP: u32 = 0x0205;
pub const WM_POWERBROADCAST: u32 = 0x0218;
pub const WM_APP: u32 = 0x8000;
pub const WM_TRAYICON: u32 = WM_APP + 1;

pub const SIZE_MINIMIZED: WPARAM = 1;
pub const SC_MINIMIZE: WPARAM = 0xF020;
pub const SC_MONITORPOWER: WPARAM = 0xF170;

pub const BM_GETCHECK: u32 = 0x00F0;
pub const BM_SETCHECK: u32 = 0x00F1;
pub const BST_UNCHECKED: WPARAM = 0;
pub const BST_CHECKED: WPARAM = 1;
pub const BN_CLICKED: u16 = 0;

// 图标、弹窗与系统参数
pub const ICON_SMALL: WPARAM = 0;
pub const ICON_BIG: WPARAM = 1;
pub const IMAGE_ICON: u32 = 1;
pub const LR_SHARED: u32 = 0x0000_8000;
pub const SW_HIDE: i32 = 0;
pub const SW_SHOW: i32 = 5;
pub const SW_RESTORE: i32 = 9;
pub const MB_OK: u32 = 0x0000_0000;
pub const MB_YESNOCANCEL: u32 = 0x0000_0003;
pub const MB_YESNO: u32 = 0x0000_0004;
pub const MB_ICONWARNING: u32 = 0x0000_0030;
pub const IDCANCEL_CMD: isize = 2;
pub const IDCANCEL_RES: i32 = 2;
pub const IDYES_RES: i32 = 6;
pub const IDC_ARROW: *const u16 = 32512usize as *const u16;
pub const IDI_APPLICATION: *const u16 = 32512usize as *const u16;
pub const IDI_APP_ICON: *const u16 = 1usize as *const u16;
pub const COLOR_BTNFACE: i32 = 15;
pub const TRANSPARENT: i32 = 1;
pub const DEFAULT_CHARSET: u32 = 1;
pub const CLEARTYPE_QUALITY: u32 = 5;
pub const SM_CXSCREEN: i32 = 0;
pub const SM_CYSCREEN: i32 = 1;
pub const SM_CXICON: i32 = 11;
pub const SM_CYICON: i32 = 12;
pub const SM_CXSMICON: i32 = 49;
pub const SM_CYSMICON: i32 = 50;
pub const LOGPIXELSX: i32 = 88;

// 托盘与菜单标志
pub const TRAY_ICON_ID: u32 = 1;
pub const NIM_ADD: u32 = 0x0000_0000;
pub const NIM_MODIFY: u32 = 0x0000_0001;
pub const NIM_DELETE: u32 = 0x0000_0002;
pub const NIF_MESSAGE: u32 = 0x0000_0001;
pub const NIF_ICON: u32 = 0x0000_0002;
pub const NIF_TIP: u32 = 0x0000_0004;

pub const MF_STRING: u32 = 0x0000_0000;
pub const MF_CHECKED: u32 = 0x0000_0008;
pub const MF_POPUP: u32 = 0x0000_0010;
pub const MF_SEPARATOR: u32 = 0x0000_0800;
pub const TPM_RIGHTBUTTON: u32 = 0x0002;
pub const TPM_BOTTOMALIGN: u32 = 0x0020;
pub const TPM_NONOTIFY: u32 = 0x0080;
pub const TPM_RETURNCMD: u32 = 0x0100;


#[link(name = "kernel32")]
extern "system" {
    pub fn SetThreadExecutionState(es_flags: u32) -> u32;
    pub fn PowerCreateRequest(context: *const REASON_CONTEXT) -> HANDLE;
    pub fn PowerSetRequest(power_request: HANDLE, request_type: i32) -> i32;
    pub fn PowerClearRequest(power_request: HANDLE, request_type: i32) -> i32;
    pub fn GetModuleHandleW(lp_module_name: *const u16) -> HINSTANCE;
    pub fn GetLocalTime(lp_system_time: *mut SYSTEMTIME);
    pub fn SystemTimeToFileTime(lp_system_time: *const SYSTEMTIME, lp_file_time: *mut FILETIME) -> i32;
    pub fn FileTimeToSystemTime(lp_file_time: *const FILETIME, lp_system_time: *mut SYSTEMTIME) -> i32;
    pub fn GetTickCount() -> u32;
    pub fn GetTickCount64() -> u64;
    pub fn GetSystemPowerStatus(lp_system_power_status: *mut SYSTEM_POWER_STATUS) -> i32;
    pub fn CreateMutexW(
        lp_mutex_attributes: *mut c_void,
        b_initial_owner: i32,
        lp_name: *const u16,
    ) -> HANDLE;
    pub fn CloseHandle(h_object: HANDLE) -> i32;
    pub fn LocalFree(h_mem: *mut c_void) -> *mut c_void;
    pub fn GetLastError() -> u32;
    pub fn GetCurrentProcess() -> HANDLE;
    pub fn Sleep(dw_milliseconds: u32);
}

#[link(name = "powrprof")]
extern "system" {
    pub fn PowerGetActiveScheme(
        user_root_power_key: *mut c_void,
        active_policy_guid: *mut *mut GUID,
    ) -> u32;
    pub fn PowerReadACValueIndex(
        root_power_key: *mut c_void,
        scheme_guid: *const GUID,
        sub_group_of_power_settings_guid: *const GUID,
        power_setting_guid: *const GUID,
        ac_value_index: *mut u32,
    ) -> u32;
    pub fn PowerReadDCValueIndex(
        root_power_key: *mut c_void,
        scheme_guid: *const GUID,
        sub_group_of_power_settings_guid: *const GUID,
        power_setting_guid: *const GUID,
        dc_value_index: *mut u32,
    ) -> u32;
    pub fn PowerWriteACValueIndex(
        root_power_key: *mut c_void,
        scheme_guid: *const GUID,
        sub_group_of_power_settings_guid: *const GUID,
        power_setting_guid: *const GUID,
        ac_value_index: u32,
    ) -> u32;
    pub fn PowerWriteDCValueIndex(
        root_power_key: *mut c_void,
        scheme_guid: *const GUID,
        sub_group_of_power_settings_guid: *const GUID,
        power_setting_guid: *const GUID,
        dc_value_index: u32,
    ) -> u32;
    pub fn PowerSetActiveScheme(user_root_power_key: *mut c_void, scheme_guid: *const GUID) -> u32;
}

#[link(name = "user32")]
extern "system" {
    pub fn RegisterClassW(lp_wnd_class: *const WNDCLASSW) -> u16;
    pub fn CreateWindowExW(
        dw_ex_style: u32,
        lp_class_name: *const u16,
        lp_window_name: *const u16,
        dw_style: u32,
        x: i32,
        y: i32,
        n_width: i32,
        n_height: i32,
        h_wnd_parent: HWND,
        h_menu: HMENU,
        h_instance: HINSTANCE,
        lp_param: *mut c_void,
    ) -> HWND;
    pub fn DefWindowProcW(h_wnd: HWND, msg: u32, w_param: WPARAM, l_param: LPARAM) -> LRESULT;
    pub fn DestroyWindow(h_wnd: HWND) -> i32;
    pub fn FindWindowW(lp_class_name: *const u16, lp_window_name: *const u16) -> HWND;
    pub fn IsWindow(h_wnd: HWND) -> i32;
    pub fn IsWindowVisible(h_wnd: HWND) -> i32;
    pub fn GetWindowRect(h_wnd: HWND, lp_rect: *mut RECT) -> i32;
    pub fn GetActiveWindow() -> HWND;
    pub fn IsDialogMessageW(h_dlg: HWND, lp_msg: *mut MSG) -> i32;
    pub fn GetMessageW(
        lp_msg: *mut MSG,
        h_wnd: HWND,
        w_msg_filter_min: u32,
        w_msg_filter_max: u32,
    ) -> i32;
    pub fn TranslateMessage(lp_msg: *const MSG) -> i32;
    pub fn DispatchMessageW(lp_msg: *const MSG) -> LRESULT;
    pub fn PostQuitMessage(n_exit_code: i32);
    pub fn ShowWindow(h_wnd: HWND, n_cmd_show: i32) -> i32;
    pub fn UpdateWindow(h_wnd: HWND) -> i32;
    pub fn IsIconic(h_wnd: HWND) -> i32;
    pub fn SetForegroundWindow(h_wnd: HWND) -> i32;
    pub fn AllowSetForegroundWindow(dw_process_id: u32) -> i32;
    pub fn GetWindowThreadProcessId(h_wnd: HWND, lpdw_process_id: *mut u32) -> u32;
    pub fn EnableWindow(h_wnd: HWND, b_enable: i32) -> i32;
    pub fn GetWindowTextW(h_wnd: HWND, lp_string: *mut u16, n_max_count: i32) -> i32;
    pub fn MessageBoxW(
        h_wnd: HWND,
        lp_text: *const u16,
        lp_caption: *const u16,
        u_type: u32,
    ) -> i32;
    pub fn LoadCursorW(h_instance: HINSTANCE, lp_cursor_name: *const u16) -> HCURSOR;
    pub fn LoadIconW(h_instance: HINSTANCE, lp_icon_name: *const u16) -> HICON;
    pub fn LoadImageW(
        h_inst: HINSTANCE,
        name: *const u16,
        img_type: u32,
        cx: i32,
        cy: i32,
        fu_load: u32,
    ) -> *mut c_void;
    pub fn SendMessageW(h_wnd: HWND, msg: u32, w_param: WPARAM, l_param: LPARAM) -> LRESULT;
    pub fn PostMessageW(h_wnd: HWND, msg: u32, w_param: WPARAM, l_param: LPARAM) -> i32;
    pub fn SetWindowTextW(h_wnd: HWND, lp_string: *const u16) -> i32;
    pub fn ShutdownBlockReasonCreate(h_wnd: HWND, pwsz_reason: *const u16) -> i32;
    pub fn ShutdownBlockReasonDestroy(h_wnd: HWND) -> i32;
    pub fn SetTimer(
        h_wnd: HWND,
        n_id_event: usize,
        u_elapse: u32,
        lp_timer_func: *const c_void,
    ) -> usize;
    pub fn KillTimer(h_wnd: HWND, u_id_event: usize) -> i32;
    pub fn GetSysColor(n_index: i32) -> u32;
    pub fn GetSysColorBrush(n_index: i32) -> HBRUSH;
    pub fn GetSystemMetrics(n_index: i32) -> i32;
    pub fn AdjustWindowRectEx(
        lp_rect: *mut RECT,
        dw_style: u32,
        b_menu: i32,
        dw_ex_style: u32,
    ) -> i32;
    pub fn SetProcessDPIAware() -> i32;
    pub fn GetDC(h_wnd: HWND) -> HDC;
    pub fn ReleaseDC(h_wnd: HWND, h_dc: HDC) -> i32;
    pub fn CreateMenu() -> HMENU;
    pub fn CreatePopupMenu() -> HMENU;
    pub fn AppendMenuW(
        h_menu: HMENU,
        u_flags: u32,
        u_id_new_item: usize,
        lp_new_item: *const u16,
    ) -> i32;
    pub fn TrackPopupMenu(
        h_menu: HMENU,
        u_flags: u32,
        x: i32,
        y: i32,
        n_reserved: i32,
        h_wnd: HWND,
        prc_rect: *const RECT,
    ) -> i32;
    pub fn DestroyMenu(h_menu: HMENU) -> i32;
    pub fn GetCursorPos(lp_point: *mut POINT) -> i32;
    pub fn GetLastInputInfo(plii: *mut LASTINPUTINFO) -> i32;
    pub fn RegisterWindowMessageW(lp_string: *const u16) -> u32;
    pub fn RegisterPowerSettingNotification(
        h_recipient: HANDLE,
        power_setting_guid: *const GUID,
        flags: u32,
    ) -> HANDLE;
    pub fn UnregisterPowerSettingNotification(handle: HANDLE) -> i32;
    pub fn ExitWindowsEx(u_flags: u32, dw_reason: u32) -> i32;
    pub fn EnumDisplayMonitors(
        hdc: HDC,
        lprc_clip: *const RECT,
        lpfn_enum: Option<unsafe extern "system" fn(HMONITOR, HDC, *mut RECT, LPARAM) -> i32>,
        dw_data: LPARAM,
    ) -> i32;
}

#[link(name = "dxva2")]
extern "system" {
    pub fn GetNumberOfPhysicalMonitorsFromHMONITOR(
        h_monitor: HMONITOR,
        pdw_number_of_physical_monitors: *mut u32,
    ) -> i32;
    pub fn GetPhysicalMonitorsFromHMONITOR(
        h_monitor: HMONITOR,
        dw_physical_monitor_array_size: u32,
        p_physical_monitor_array: *mut PHYSICAL_MONITOR,
    ) -> i32;
    pub fn DestroyPhysicalMonitors(
        dw_physical_monitor_array_size: u32,
        p_physical_monitor_array: *const PHYSICAL_MONITOR,
    ) -> i32;
    pub fn GetVCPFeatureAndVCPFeatureReply(
        h_monitor: HANDLE,
        b_vcp_code: u8,
        pvct: *mut u32,
        pdw_current_value: *mut u32,
        pdw_maximum_value: *mut u32,
    ) -> i32;
}

#[link(name = "gdi32")]
extern "system" {
    pub fn CreateFontW(
        c_height: i32,
        c_width: i32,
        c_escapement: i32,
        c_orientation: i32,
        c_weight: i32,
        b_italic: u32,
        b_underline: u32,
        b_strike_out: u32,
        i_char_set: u32,
        i_out_precision: u32,
        i_clip_precision: u32,
        i_quality: u32,
        i_pitch_and_family: u32,
        psz_face_name: *const u16,
    ) -> HFONT;
    pub fn DeleteObject(ho: *mut c_void) -> i32;
    pub fn SetBkMode(hdc: HDC, mode: i32) -> i32;
    pub fn SetBkColor(hdc: HDC, color: u32) -> u32;
    pub fn GetDeviceCaps(hdc: HDC, index: i32) -> i32;
}

#[link(name = "shell32")]
extern "system" {
    pub fn Shell_NotifyIconW(dw_message: u32, lp_data: *const NOTIFYICONDATAW) -> i32;
}

#[link(name = "ole32")]
extern "system" {
    pub fn CoInitializeEx(pv_reserved: *mut c_void, dw_co_init: u32) -> i32;
    pub fn CoUninitialize();
    pub fn CoTaskMemFree(pv: *mut c_void);
    pub fn CoCreateInstance(
        rclsid: *const GUID,
        p_unk_outer: *mut c_void,
        dw_cls_context: u32,
        riid: *const GUID,
        ppv: *mut *mut c_void,
    ) -> i32;
}

#[link(name = "advapi32")]
extern "system" {
    pub fn OpenProcessToken(
        process_handle: HANDLE,
        desired_access: u32,
        token_handle: *mut HANDLE,
    ) -> i32;
    pub fn LookupPrivilegeValueW(
        lp_system_name: *const u16,
        lp_name: *const u16,
        lp_luid: *mut LUID,
    ) -> i32;
    pub fn AdjustTokenPrivileges(
        token_handle: HANDLE,
        disable_all_privileges: i32,
        new_state: *const TOKEN_PRIVILEGES,
        buffer_length: u32,
        previous_state: *mut TOKEN_PRIVILEGES,
        return_length: *mut u32,
    ) -> i32;
    pub fn RegCreateKeyExW(
        h_key: HKEY,
        lp_sub_key: *const u16,
        reserved: u32,
        lp_class: *const u16,
        dw_options: u32,
        sam_desired: u32,
        lp_security_attributes: *const c_void,
        phk_result: *mut HKEY,
        lpdw_disposition: *mut u32,
    ) -> i32;
    pub fn RegOpenKeyExW(
        h_key: HKEY,
        lp_sub_key: *const u16,
        ul_options: u32,
        sam_desired: u32,
        phk_result: *mut HKEY,
    ) -> i32;
    pub fn RegQueryValueExW(
        h_key: HKEY,
        lp_value_name: *const u16,
        lp_reserved: *mut u32,
        lp_type: *mut u32,
        lp_data: *mut u8,
        lpcb_data: *mut u32,
    ) -> i32;
    pub fn RegSetValueExW(
        h_key: HKEY,
        lp_value_name: *const u16,
        reserved: u32,
        dw_type: u32,
        lp_data: *const u8,
        cb_data: u32,
    ) -> i32;
    pub fn RegDeleteValueW(h_key: HKEY, lp_value_name: *const u16) -> i32;
    pub fn RegCloseKey(h_key: HKEY) -> i32;
}

pub enum EditNum {
    Empty,
    Value(u32),
    Invalid,
}

pub fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn write_wide_fixed(dst: &mut [u16], s: &str) {
    dst.fill(0);
    let max_len = dst.len().saturating_sub(1);
    for (i, ch) in s.encode_utf16().take(max_len).enumerate() {
        dst[i] = ch;
    }
}

pub fn scale(px: i32) -> i32 {
    let dpi = DPI_VALUE.load(Ordering::SeqCst);
    (px * dpi + 48) / 96
}


pub fn ft_to_u64(ft: FILETIME) -> u64 {
    ((ft.dw_high_date_time as u64) << 32) | (ft.dw_low_date_time as u64)
}

pub fn u64_to_ft(val: u64) -> FILETIME {
    FILETIME {
        dw_low_date_time: val as u32,
        dw_high_date_time: (val >> 32) as u32,
    }
}

pub unsafe fn now_local_st() -> SYSTEMTIME {
    let mut st: SYSTEMTIME = mem::zeroed();
    GetLocalTime(&mut st);
    st
}

pub unsafe fn st_to_ft(st: &SYSTEMTIME) -> Option<u64> {
    let mut ft = FILETIME {
        dw_low_date_time: 0,
        dw_high_date_time: 0,
    };
    if SystemTimeToFileTime(st, &mut ft) == 0 {
        None
    } else {
        Some(ft_to_u64(ft))
    }
}

pub unsafe fn ft_to_st(val: u64) -> Option<SYSTEMTIME> {
    let ft = u64_to_ft(val);
    let mut st: SYSTEMTIME = mem::zeroed();
    if FileTimeToSystemTime(&ft, &mut st) == 0 {
        None
    } else {
        Some(st)
    }
}

pub unsafe fn now_local_ft() -> u64 {
    let st = now_local_st();
    st_to_ft(&st).unwrap_or(0)
}

pub fn now_hms() -> String {
    let st = unsafe { now_local_st() };
    format!("{:02}:{:02}:{:02}", st.w_hour, st.w_minute, st.w_second)
}

pub fn format_duration(total_secs: u64) -> String {
    let h = total_secs / 3600;
    let m = (total_secs % 3600) / 60;
    let s = total_secs % 60;
    format!("{:02}:{:02}:{:02}", h, m, s)
}

pub fn format_timeout_secs(secs: u32) -> String {
    if secs == 0 {
        "从不".to_string()
    } else if secs % 60 == 0 {
        format!("{}分", secs / 60)
    } else if secs < 60 {
        format!("{}秒", secs)
    } else {
        format!("{}分{}秒", secs / 60, secs % 60)
    }
}

pub fn secs_to_edit_mins(secs: u32) -> u32 {
    if secs == 0 {
        0
    } else {
        (secs.saturating_add(59)) / 60
    }
}

pub fn format_target_label(now_st: &SYSTEMTIME, now_ft: u64, target_st: &SYSTEMTIME) -> String {
    let same_date = |a: &SYSTEMTIME, b: &SYSTEMTIME| {
        a.w_year == b.w_year && a.w_month == b.w_month && a.w_day == b.w_day
    };
    let day_tag = if same_date(now_st, target_st) {
        "今天".to_string()
    } else if unsafe { ft_to_st(now_ft + TICKS_PER_DAY) }
        .map(|tmr| same_date(&tmr, target_st))
        .unwrap_or(false)
    {
        "明天".to_string()
    } else {
        format!("{}月{}日", target_st.w_month, target_st.w_day)
    };
    format!(
        "{} {:02}:{:02}:{:02}",
        day_tag, target_st.w_hour, target_st.w_minute, target_st.w_second
    )
}


pub unsafe fn is_on_ac_power() -> bool {
    let mut sps: SYSTEM_POWER_STATUS = mem::zeroed();
    if GetSystemPowerStatus(&mut sps) != 0 {
        sps.ac_line_status != 0
    } else {
        true
    }
}


pub unsafe fn set_ctrl_text(hwnd: HWND, text: &str) {
    if !hwnd.is_null() {
        let wide = to_wide(text);
        SetWindowTextW(hwnd, wide.as_ptr());
    }
}

pub unsafe fn read_edit_num(hwnd: HWND) -> EditNum {
    let mut buf = [0u16; 32];
    let len = GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
    if len <= 0 {
        return EditNum::Empty;
    }
    let s = String::from_utf16_lossy(&buf[..len as usize]);
    let trimmed = s.trim();
    if trimmed.is_empty() {
        EditNum::Empty
    } else {
        match trimmed.parse::<u32>() {
            Ok(v) => EditNum::Value(v),
            Err(_) => EditNum::Invalid,
        }
    }
}

pub unsafe fn msgbox_owner(hwnd: HWND) -> HWND {
    if !hwnd.is_null() && IsWindowVisible(hwnd) != 0 {
        hwnd
    } else {
        ptr::null_mut()
    }
}

pub unsafe fn warn_box(hwnd: HWND, text: &str) {
    let msg = to_wide(text);
    let cap = to_wide(APP_TITLE);
    MessageBoxW(
        msgbox_owner(hwnd),
        msg.as_ptr(),
        cap.as_ptr(),
        MB_OK | MB_ICONWARNING,
    );
}

pub unsafe fn ask_yes_no_warn(hwnd: HWND, text: &str) -> bool {
    let msg = to_wide(text);
    let cap = to_wide(APP_TITLE);
    MessageBoxW(
        msgbox_owner(hwnd),
        msg.as_ptr(),
        cap.as_ptr(),
        MB_YESNO | MB_ICONWARNING,
    ) == IDYES_RES
}

pub unsafe fn ask_yes_no_cancel_warn(hwnd: HWND, text: &str) -> i32 {
    let msg = to_wide(text);
    let cap = to_wide(APP_TITLE);
    MessageBoxW(
        msgbox_owner(hwnd),
        msg.as_ptr(),
        cap.as_ptr(),
        MB_YESNOCANCEL | MB_ICONWARNING,
    )
}


pub unsafe fn set_checkbox_ui(hwnd: HWND, checked: bool) {
    if !hwnd.is_null() {
        SendMessageW(
            hwnd,
            BM_SETCHECK,
            if checked { BST_CHECKED } else { BST_UNCHECKED },
            0,
        );
    }
}

pub unsafe fn center_window_pos(parent: HWND, win_w: i32, win_h: i32) -> (i32, i32) {
    let screen_w = GetSystemMetrics(SM_CXSCREEN);
    let screen_h = GetSystemMetrics(SM_CYSCREEN);
    let (mut x, mut y) = ((screen_w - win_w) / 2, (screen_h - win_h) / 2);

    if !parent.is_null() && IsWindowVisible(parent) != 0 && IsIconic(parent) == 0 {
        let mut rc = RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        if GetWindowRect(parent, &mut rc) != 0 {
            x = rc.left + ((rc.right - rc.left) - win_w) / 2;
            y = rc.top + ((rc.bottom - rc.top) - win_h) / 2;
        }
    }

    let max_x = (screen_w - win_w).max(0);
    let max_y = (screen_h - win_h).max(0);
    (x.clamp(0, max_x), y.clamp(0, max_y))
}

