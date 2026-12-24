#![windows_subsystem = "windows"]

use std::ffi::c_void;
use std::mem;
use std::ptr;
use std::sync::atomic::{
    AtomicBool, AtomicI32, AtomicIsize, AtomicU32, AtomicU64, AtomicU8, Ordering,
};
use std::sync::Mutex;

type HANDLE = *mut c_void;
type HWND = *mut c_void;
type HINSTANCE = *mut c_void;
type HICON = *mut c_void;
type HCURSOR = *mut c_void;
type HBRUSH = *mut c_void;
type HMENU = *mut c_void;
type HFONT = *mut c_void;
type HDC = *mut c_void;
type WPARAM = usize;
type LPARAM = isize;
type LRESULT = isize;

#[repr(C)]
struct WNDCLASSW {
    style: u32,
    lpfn_wnd_proc: Option<unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT>,
    cb_cls_extra: i32,
    cb_wnd_extra: i32,
    h_instance: HINSTANCE,
    h_icon: HICON,
    h_cursor: HCURSOR,
    hbr_background: HBRUSH,
    lpsz_menu_name: *const u16,
    lpsz_class_name: *const u16,
}

#[repr(C)]
struct POINT {
    x: i32,
    y: i32,
}

#[repr(C)]
struct RECT {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[repr(C)]
struct MSG {
    hwnd: HWND,
    message: u32,
    w_param: WPARAM,
    l_param: LPARAM,
    time: u32,
    pt: POINT,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct SYSTEMTIME {
    w_year: u16,
    w_month: u16,
    w_day_of_week: u16,
    w_day: u16,
    w_hour: u16,
    w_minute: u16,
    w_second: u16,
    w_milliseconds: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct FILETIME {
    dw_low_date_time: u32,
    dw_high_date_time: u32,
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq)]
struct GUID {
    data1: u32,
    data2: u16,
    data3: u16,
    data4: [u8; 8],
}

#[repr(C)]
struct NOTIFYICONDATAW {
    cb_size: u32,
    h_wnd: HWND,
    u_id: u32,
    u_flags: u32,
    u_callback_message: u32,
    h_icon: HICON,
    sz_tip: [u16; 128],
    dw_state: u32,
    dw_state_mask: u32,
    sz_info: [u16; 256],
    u_timeout_or_version: u32,
    sz_info_title: [u16; 64],
    dw_info_flags: u32,
    guid_item: GUID,
    h_balloon_icon: HICON,
}

#[repr(C)]
struct LUID {
    low_part: u32,
    high_part: i32,
}

#[repr(C)]
struct LUID_AND_ATTRIBUTES {
    luid: LUID,
    attributes: u32,
}

#[repr(C)]
struct TOKEN_PRIVILEGES {
    privilege_count: u32,
    privileges: [LUID_AND_ATTRIBUTES; 1],
}

#[repr(C)]
struct REASON_CONTEXT {
    version: u32,
    flags: u32,
    simple_reason_string: *const u16,
}

#[derive(Clone, Copy)]
struct DisplayTimeoutBackup {
    scheme_guid: GUID,
    ac_seconds: u32,
    dc_seconds: u32,
}

// 实例与窗口标识
const CLASS_NAME: &str = "KeepAwakeGuiWindowClass";
const SINGLE_INSTANCE_MUTEX: &str = "Local\\KeepAwakeGui_SingleInstance_Mutex_9F3A7B1C";
const SHOW_EXISTING_MSG_NAME: &str = "KeepAwakeGui_ShowExistingWindow";
const SHUTDOWN_REASON: &str = "后台任务正在运行，已启用禁止关机保护";

// COM 与电源 GUID
const GUID_NULL: GUID = GUID {
    data1: 0,
    data2: 0,
    data3: 0,
    data4: [0; 8],
};
const CLSID_MMDEVICE_ENUMERATOR: GUID = GUID {
    data1: 0xBCDE_0395,
    data2: 0xE52F,
    data3: 0x467C,
    data4: [0x8E, 0x3D, 0xC4, 0x57, 0x92, 0x91, 0x69, 0x2E],
};
const IID_IMMDEVICE_ENUMERATOR: GUID = GUID {
    data1: 0xA956_64D2,
    data2: 0x9614,
    data3: 0x4F35,
    data4: [0xA7, 0x46, 0xDE, 0x8D, 0xB6, 0x36, 0x17, 0xE6],
};
const IID_IAUDIO_ENDPOINT_VOLUME: GUID = GUID {
    data1: 0x5CDF_2C82,
    data2: 0x841E,
    data3: 0x4546,
    data4: [0x97, 0x22, 0x0C, 0xF7, 0x40, 0x78, 0x22, 0x9A],
};
const GUID_CONSOLE_DISPLAY_STATE: GUID = GUID {
    data1: 0x6FE6_9556,
    data2: 0x704A,
    data3: 0x47A0,
    data4: [0x8F, 0x24, 0xC2, 0x8D, 0x93, 0x6F, 0xDA, 0x47],
};
const GUID_VIDEO_SUBGROUP: GUID = GUID {
    data1: 0x7516_B95F,
    data2: 0xF776,
    data3: 0x4464,
    data4: [0x8C, 0x53, 0x06, 0x16, 0x7F, 0x40, 0xCC, 0x99],
};
const GUID_VIDEO_POWERDOWN_TIMEOUT: GUID = GUID {
    data1: 0x3C0B_C021,
    data2: 0xC8A8,
    data3: 0x4E07,
    data4: [0xA9, 0x73, 0x6B, 0x14, 0xCB, 0xCB, 0x2B, 0x7E],
};

// COM 与音频常量
const COINIT_APARTMENTTHREADED: u32 = 0x2;
const CLSCTX_INPROC_SERVER: u32 = 0x1;
const CLSCTX_ALL: u32 = 0x17;
const E_RENDER: u32 = 0;
const E_CONSOLE: u32 = 0;
const DEVICE_STATE_ACTIVE: u32 = 0x0000_0001;
const HRESULT_ERROR_NOT_FOUND: i32 = 0x8007_0490u32 as i32;
const MAX_UNMUTE_RETRIES: u32 = 20;
const UNMUTE_RETRY_MS: u32 = 1000;

// 电源与关机常量
const ES_SYSTEM_REQUIRED: u32 = 0x0000_0001;
const ES_CONTINUOUS: u32 = 0x8000_0000;
const POWER_REQUEST_CONTEXT_VERSION: u32 = 0;
const POWER_REQUEST_CONTEXT_SIMPLE_STRING: u32 = 0x0000_0001;
const POWER_REQUEST_SYSTEM_REQUIRED: i32 = 1;
const INVALID_HANDLE_VALUE: HANDLE = -1isize as HANDLE;

const DEVICE_NOTIFY_WINDOW_HANDLE: u32 = 0x0000_0000;
const PBT_APMRESUMESUSPEND: WPARAM = 0x0007;
const PBT_APMRESUMEAUTOMATIC: WPARAM = 0x0012;
const PBT_POWERSETTINGCHANGE: WPARAM = 0x8013;

const TOKEN_QUERY: u32 = 0x0008;
const TOKEN_ADJUST_PRIVILEGES: u32 = 0x0020;
const SE_PRIVILEGE_ENABLED: u32 = 0x0000_0002;
const EWX_POWEROFF: u32 = 0x0000_0008;
const EWX_FORCEIFHUNG: u32 = 0x0000_0010;
const SHTDN_REASON_MAJOR_OTHER: u32 = 0x0000_0000;
const SHTDN_REASON_MINOR_OTHER: u32 = 0x0000_0000;
const SHTDN_REASON_FLAG_PLANNED: u32 = 0x8000_0000;

const ERROR_SUCCESS: u32 = 0;
const ERROR_ALREADY_EXISTS: u32 = 183;
const ASFW_ANY: u32 = 0xFFFF_FFFF;
const TICKS_PER_SEC: u64 = 10_000_000;
const TICKS_PER_DAY: u64 = 86_400 * TICKS_PER_SEC;
const OVERDUE_CANCEL_SECS: u64 = 300;
const MAX_COUNTDOWN_MINS: u64 = 720 * 60;

// 窗口与控件样式
const WS_EX_CLIENTEDGE: u32 = 0x0000_0200;
const WS_OVERLAPPED: u32 = 0x0000_0000;
const WS_CAPTION: u32 = 0x00C0_0000;
const WS_SYSMENU: u32 = 0x0008_0000;
const WS_MINIMIZEBOX: u32 = 0x0002_0000;
const WS_GROUP: u32 = 0x0002_0000;
const WS_CHILD: u32 = 0x4000_0000;
const WS_VISIBLE: u32 = 0x1000_0000;
const WS_TABSTOP: u32 = 0x0001_0000;
const BS_PUSHBUTTON: u32 = 0x0000_0000;
const BS_AUTOCHECKBOX: u32 = 0x0000_0003;
const BS_GROUPBOX: u32 = 0x0000_0007;
const BS_AUTORADIOBUTTON: u32 = 0x0000_0009;
const SS_LEFT: u32 = 0x0000_0000;
const SS_CENTER: u32 = 0x0000_0001;
const ES_CENTER: u32 = 0x0001;
const ES_NUMBER: u32 = 0x2000;
const EM_SETLIMITTEXT: u32 = 0x00C5;

// 窗口消息
const WM_NULL: u32 = 0x0000;
const WM_CREATE: u32 = 0x0001;
const WM_DESTROY: u32 = 0x0002;
const WM_SIZE: u32 = 0x0005;
const WM_QUERYENDSESSION: u32 = 0x0011;
const WM_ENDSESSION: u32 = 0x0016;
const WM_SETFONT: u32 = 0x0030;
const WM_SETICON: u32 = 0x0080;
const WM_COMMAND: u32 = 0x0111;
const WM_SYSCOMMAND: u32 = 0x0112;
const WM_TIMER: u32 = 0x0113;
const WM_CTLCOLORSTATIC: u32 = 0x0138;
const WM_LBUTTONUP: u32 = 0x0202;
const WM_RBUTTONUP: u32 = 0x0205;
const WM_POWERBROADCAST: u32 = 0x0218;
const WM_APP: u32 = 0x8000;
const WM_TRAYICON: u32 = WM_APP + 1;

const SIZE_MINIMIZED: WPARAM = 1;
const SC_MINIMIZE: WPARAM = 0xF020;
const SC_MONITORPOWER: WPARAM = 0xF170;

const BM_GETCHECK: u32 = 0x00F0;
const BM_SETCHECK: u32 = 0x00F1;
const BST_UNCHECKED: WPARAM = 0;
const BST_CHECKED: WPARAM = 1;
const BN_CLICKED: u16 = 0;

// 图标、弹窗与系统参数
const ICON_SMALL: WPARAM = 0;
const ICON_BIG: WPARAM = 1;
const IMAGE_ICON: u32 = 1;
const LR_SHARED: u32 = 0x0000_8000;
const SW_HIDE: i32 = 0;
const SW_SHOW: i32 = 5;
const SW_RESTORE: i32 = 9;
const MB_OK: u32 = 0x0000_0000;
const MB_ICONWARNING: u32 = 0x0000_0030;
const IDC_ARROW: *const u16 = 32512usize as *const u16;
const IDI_APPLICATION: *const u16 = 32512usize as *const u16;
const IDI_APP_ICON: *const u16 = 1usize as *const u16;
const COLOR_BTNFACE: i32 = 15;
const TRANSPARENT: i32 = 1;
const DEFAULT_CHARSET: u32 = 1;
const CLEARTYPE_QUALITY: u32 = 5;
const SM_CXSCREEN: i32 = 0;
const SM_CYSCREEN: i32 = 1;
const SM_CXICON: i32 = 11;
const SM_CYICON: i32 = 12;
const SM_CXSMICON: i32 = 49;
const SM_CYSMICON: i32 = 50;
const LOGPIXELSX: i32 = 88;

// 托盘与菜单标志
const TRAY_ICON_ID: u32 = 1;
const NIM_ADD: u32 = 0x0000_0000;
const NIM_MODIFY: u32 = 0x0000_0001;
const NIM_DELETE: u32 = 0x0000_0002;
const NIF_MESSAGE: u32 = 0x0000_0001;
const NIF_ICON: u32 = 0x0000_0002;
const NIF_TIP: u32 = 0x0000_0004;

const MF_STRING: u32 = 0x0000_0000;
const MF_CHECKED: u32 = 0x0000_0008;
const MF_SEPARATOR: u32 = 0x0000_0800;
const TPM_RIGHTBUTTON: u32 = 0x0002;
const TPM_BOTTOMALIGN: u32 = 0x0020;
const TPM_NONOTIFY: u32 = 0x0080;
const TPM_RETURNCMD: u32 = 0x0100;

// 控件与定时器 ID
const ID_CHK_SLEEP: isize = 1001;
const ID_CHK_SHUTDOWN: isize = 1002;
const ID_CHK_MUTE_OFF: isize = 1003;
const ID_BTN_SCREEN_OFF: isize = 1004;
const ID_GRP_SCHED: isize = 1005;
const ID_RADIO_COUNTDOWN: isize = 1006;
const ID_RADIO_AT_TIME: isize = 1007;
const ID_EDIT_CD_HOUR: isize = 1008;
const ID_EDIT_CD_MIN: isize = 1009;
const ID_EDIT_AT_HOUR: isize = 1010;
const ID_EDIT_AT_MIN: isize = 1011;
const ID_BTN_SCHED_START: isize = 1012;
const ID_BTN_SCHED_CANCEL: isize = 1013;
const ID_LBL_SCHED_STATUS: isize = 1014;
const ID_LBL_STATUS: isize = 1015;

const TIMER_SCREEN_OFF: usize = 1;
const TIMER_SHUTDOWN_TICK: usize = 2;
const TIMER_UNMUTE_RETRY: usize = 3;
const TIMER_SCREEN_OFF_VERIFY: usize = 4;

// 托盘右键菜单 ID
const ID_MENU_SHOW: usize = 2001;
const ID_MENU_TOGGLE_SLEEP: usize = 2002;
const ID_MENU_TOGGLE_SHUTDOWN: usize = 2003;
const ID_MENU_TOGGLE_MUTE_OFF: usize = 2004;
const ID_MENU_SCREEN_OFF: usize = 2005;
const ID_MENU_CANCEL_SCHED: usize = 2006;
const ID_MENU_EXIT: usize = 2007;

// 全局状态
static PREVENT_SLEEP: AtomicBool = AtomicBool::new(false);
static PREVENT_SHUTDOWN: AtomicBool = AtomicBool::new(false);
static ALLOW_SELF_SHUTDOWN: AtomicBool = AtomicBool::new(false);
static MUTE_ON_SCREEN_OFF: AtomicBool = AtomicBool::new(true);
static MUTED_BY_APP: AtomicBool = AtomicBool::new(false);
static UNMUTE_PENDING: AtomicBool = AtomicBool::new(false);
static UNMUTE_RETRY_COUNT: AtomicU32 = AtomicU32::new(0);
static SCREEN_SAW_OFF: AtomicBool = AtomicBool::new(false);
static SCREEN_OFF_VERIFY_STAGE: AtomicU8 = AtomicU8::new(0); // 0=无, 1=等原生息屏, 2=等兜底关屏
static SCREEN_OFF_TRIGGER_TICK: AtomicU64 = AtomicU64::new(0);

static SCHED_MODE: AtomicU8 = AtomicU8::new(0); // 0 = 倒计时, 1 = 指定未来时间
static SHUTDOWN_TARGET_FT: AtomicU64 = AtomicU64::new(0);
static LAST_TOOLTIP_MIN: AtomicU64 = AtomicU64::new(u64::MAX);

static CHK_SLEEP_HWND: AtomicIsize = AtomicIsize::new(0);
static CHK_SHUTDOWN_HWND: AtomicIsize = AtomicIsize::new(0);
static CHK_MUTE_HWND: AtomicIsize = AtomicIsize::new(0);
static RADIO_CD_HWND: AtomicIsize = AtomicIsize::new(0);
static RADIO_AT_HWND: AtomicIsize = AtomicIsize::new(0);
static EDIT_CD_HOUR_HWND: AtomicIsize = AtomicIsize::new(0);
static EDIT_CD_MIN_HWND: AtomicIsize = AtomicIsize::new(0);
static EDIT_AT_HOUR_HWND: AtomicIsize = AtomicIsize::new(0);
static EDIT_AT_MIN_HWND: AtomicIsize = AtomicIsize::new(0);
static BTN_SCHED_START_HWND: AtomicIsize = AtomicIsize::new(0);
static BTN_SCHED_CANCEL_HWND: AtomicIsize = AtomicIsize::new(0);
static LBL_SCHED_STATUS_HWND: AtomicIsize = AtomicIsize::new(0);
static STATUS_LABEL: AtomicIsize = AtomicIsize::new(0);

static FONT_HANDLE: AtomicIsize = AtomicIsize::new(0);
static TRAY_ICON: AtomicIsize = AtomicIsize::new(0);
static POWER_NOTIFY_HANDLE: AtomicIsize = AtomicIsize::new(0);
static SYSTEM_POWER_REQ: AtomicIsize = AtomicIsize::new(0);
static TASKBAR_CREATED_MSG: AtomicU32 = AtomicU32::new(0);
static SHOW_EXISTING_MSG: AtomicU32 = AtomicU32::new(0);
static DPI_VALUE: AtomicI32 = AtomicI32::new(96);

static LAST_EVENT: Mutex<String> = Mutex::new(String::new());
static SCHED_TARGET_TEXT: Mutex<String> = Mutex::new(String::new());
static MUTED_DEVICE_ID: Mutex<Option<String>> = Mutex::new(None);
static PENDING_UNMUTE_REASON: Mutex<String> = Mutex::new(String::new());
static DISPLAY_TIMEOUT_BACKUP: Mutex<Option<DisplayTimeoutBackup>> = Mutex::new(None);

#[link(name = "kernel32")]
extern "system" {
    fn SetThreadExecutionState(es_flags: u32) -> u32;
    fn PowerCreateRequest(context: *const REASON_CONTEXT) -> HANDLE;
    fn PowerSetRequest(power_request: HANDLE, request_type: i32) -> i32;
    fn PowerClearRequest(power_request: HANDLE, request_type: i32) -> i32;
    fn GetModuleHandleW(lp_module_name: *const u16) -> HINSTANCE;
    fn GetLocalTime(lp_system_time: *mut SYSTEMTIME);
    fn SystemTimeToFileTime(lp_system_time: *const SYSTEMTIME, lp_file_time: *mut FILETIME) -> i32;
    fn FileTimeToSystemTime(lp_file_time: *const FILETIME, lp_system_time: *mut SYSTEMTIME) -> i32;
    fn GetTickCount64() -> u64;
    fn CreateMutexW(
        lp_mutex_attributes: *mut c_void,
        b_initial_owner: i32,
        lp_name: *const u16,
    ) -> HANDLE;
    fn CloseHandle(h_object: HANDLE) -> i32;
    fn LocalFree(h_mem: *mut c_void) -> *mut c_void;
    fn GetLastError() -> u32;
    fn GetCurrentProcess() -> HANDLE;
    fn Sleep(dw_milliseconds: u32);
}

#[link(name = "powrprof")]
extern "system" {
    fn PowerGetActiveScheme(user_root_power_key: *mut c_void, active_policy_guid: *mut *mut GUID) -> u32;
    fn PowerReadACValueIndex(
        root_power_key: *mut c_void,
        scheme_guid: *const GUID,
        sub_group_of_power_settings_guid: *const GUID,
        power_setting_guid: *const GUID,
        ac_value_index: *mut u32,
    ) -> u32;
    fn PowerReadDCValueIndex(
        root_power_key: *mut c_void,
        scheme_guid: *const GUID,
        sub_group_of_power_settings_guid: *const GUID,
        power_setting_guid: *const GUID,
        dc_value_index: *mut u32,
    ) -> u32;
    fn PowerWriteACValueIndex(
        root_power_key: *mut c_void,
        scheme_guid: *const GUID,
        sub_group_of_power_settings_guid: *const GUID,
        power_setting_guid: *const GUID,
        ac_value_index: u32,
    ) -> u32;
    fn PowerWriteDCValueIndex(
        root_power_key: *mut c_void,
        scheme_guid: *const GUID,
        sub_group_of_power_settings_guid: *const GUID,
        power_setting_guid: *const GUID,
        dc_value_index: u32,
    ) -> u32;
    fn PowerSetActiveScheme(user_root_power_key: *mut c_void, scheme_guid: *const GUID) -> u32;
}

#[link(name = "user32")]
extern "system" {
    fn RegisterClassW(lp_wnd_class: *const WNDCLASSW) -> u16;
    fn CreateWindowExW(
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
    fn DefWindowProcW(h_wnd: HWND, msg: u32, w_param: WPARAM, l_param: LPARAM) -> LRESULT;
    fn DestroyWindow(h_wnd: HWND) -> i32;
    fn FindWindowW(lp_class_name: *const u16, lp_window_name: *const u16) -> HWND;
    fn GetMessageW(
        lp_msg: *mut MSG,
        h_wnd: HWND,
        w_msg_filter_min: u32,
        w_msg_filter_max: u32,
    ) -> i32;
    fn TranslateMessage(lp_msg: *const MSG) -> i32;
    fn DispatchMessageW(lp_msg: *const MSG) -> LRESULT;
    fn PostQuitMessage(n_exit_code: i32);
    fn ShowWindow(h_wnd: HWND, n_cmd_show: i32) -> i32;
    fn UpdateWindow(h_wnd: HWND) -> i32;
    fn IsIconic(h_wnd: HWND) -> i32;
    fn SetForegroundWindow(h_wnd: HWND) -> i32;
    fn AllowSetForegroundWindow(dw_process_id: u32) -> i32;
    fn GetWindowThreadProcessId(h_wnd: HWND, lpdw_process_id: *mut u32) -> u32;
    fn EnableWindow(h_wnd: HWND, b_enable: i32) -> i32;
    fn GetWindowTextW(h_wnd: HWND, lp_string: *mut u16, n_max_count: i32) -> i32;
    fn MessageBoxW(
        h_wnd: HWND,
        lp_text: *const u16,
        lp_caption: *const u16,
        u_type: u32,
    ) -> i32;
    fn LoadCursorW(h_instance: HINSTANCE, lp_cursor_name: *const u16) -> HCURSOR;
    fn LoadIconW(h_instance: HINSTANCE, lp_icon_name: *const u16) -> HICON;
    fn LoadImageW(
        h_inst: HINSTANCE,
        name: *const u16,
        img_type: u32,
        cx: i32,
        cy: i32,
        fu_load: u32,
    ) -> *mut c_void;
    fn SendMessageW(h_wnd: HWND, msg: u32, w_param: WPARAM, l_param: LPARAM) -> LRESULT;
    fn PostMessageW(h_wnd: HWND, msg: u32, w_param: WPARAM, l_param: LPARAM) -> i32;
    fn SetWindowTextW(h_wnd: HWND, lp_string: *const u16) -> i32;
    fn ShutdownBlockReasonCreate(h_wnd: HWND, pwsz_reason: *const u16) -> i32;
    fn ShutdownBlockReasonDestroy(h_wnd: HWND) -> i32;
    fn SetTimer(
        h_wnd: HWND,
        n_id_event: usize,
        u_elapse: u32,
        lp_timer_func: *const c_void,
    ) -> usize;
    fn KillTimer(h_wnd: HWND, u_id_event: usize) -> i32;
    fn GetSysColor(n_index: i32) -> u32;
    fn GetSysColorBrush(n_index: i32) -> HBRUSH;
    fn GetSystemMetrics(n_index: i32) -> i32;
    fn AdjustWindowRectEx(
        lp_rect: *mut RECT,
        dw_style: u32,
        b_menu: i32,
        dw_ex_style: u32,
    ) -> i32;
    fn SetProcessDPIAware() -> i32;
    fn GetDC(h_wnd: HWND) -> HDC;
    fn ReleaseDC(h_wnd: HWND, h_dc: HDC) -> i32;
    fn CreatePopupMenu() -> HMENU;
    fn AppendMenuW(
        h_menu: HMENU,
        u_flags: u32,
        u_id_new_item: usize,
        lp_new_item: *const u16,
    ) -> i32;
    fn TrackPopupMenu(
        h_menu: HMENU,
        u_flags: u32,
        x: i32,
        y: i32,
        n_reserved: i32,
        h_wnd: HWND,
        prc_rect: *const RECT,
    ) -> i32;
    fn DestroyMenu(h_menu: HMENU) -> i32;
    fn GetCursorPos(lp_point: *mut POINT) -> i32;
    fn RegisterWindowMessageW(lp_string: *const u16) -> u32;
    fn RegisterPowerSettingNotification(
        h_recipient: HANDLE,
        power_setting_guid: *const GUID,
        flags: u32,
    ) -> HANDLE;
    fn UnregisterPowerSettingNotification(handle: HANDLE) -> i32;
    fn ExitWindowsEx(u_flags: u32, dw_reason: u32) -> i32;
}

#[link(name = "gdi32")]
extern "system" {
    fn CreateFontW(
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
    fn DeleteObject(ho: *mut c_void) -> i32;
    fn SetBkMode(hdc: HDC, mode: i32) -> i32;
    fn SetBkColor(hdc: HDC, color: u32) -> u32;
    fn GetDeviceCaps(hdc: HDC, index: i32) -> i32;
}

#[link(name = "shell32")]
extern "system" {
    fn Shell_NotifyIconW(dw_message: u32, lp_data: *const NOTIFYICONDATAW) -> i32;
}

#[link(name = "ole32")]
extern "system" {
    fn CoInitializeEx(pv_reserved: *mut c_void, dw_co_init: u32) -> i32;
    fn CoUninitialize();
    fn CoTaskMemFree(pv: *mut c_void);
    fn CoCreateInstance(
        rclsid: *const GUID,
        p_unk_outer: *mut c_void,
        dw_cls_context: u32,
        riid: *const GUID,
        ppv: *mut *mut c_void,
    ) -> i32;
}

#[link(name = "advapi32")]
extern "system" {
    fn OpenProcessToken(
        process_handle: HANDLE,
        desired_access: u32,
        token_handle: *mut HANDLE,
    ) -> i32;
    fn LookupPrivilegeValueW(
        lp_system_name: *const u16,
        lp_name: *const u16,
        lp_luid: *mut LUID,
    ) -> i32;
    fn AdjustTokenPrivileges(
        token_handle: HANDLE,
        disable_all_privileges: i32,
        new_state: *const TOKEN_PRIVILEGES,
        buffer_length: u32,
        previous_state: *mut TOKEN_PRIVILEGES,
        return_length: *mut u32,
    ) -> i32;
}

enum EditNum {
    Empty,
    Value(u32),
    Invalid,
}

#[derive(Clone, Copy)]
enum UnmuteMode {
    AutoRetry,
    FinalBestEffort,
}

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn write_wide_fixed(dst: &mut [u16], s: &str) {
    dst.fill(0);
    let max_len = dst.len().saturating_sub(1);
    for (i, ch) in s.encode_utf16().take(max_len).enumerate() {
        dst[i] = ch;
    }
}

fn scale(px: i32) -> i32 {
    let dpi = DPI_VALUE.load(Ordering::SeqCst);
    (px * dpi + 48) / 96
}

fn ft_to_u64(ft: FILETIME) -> u64 {
    ((ft.dw_high_date_time as u64) << 32) | (ft.dw_low_date_time as u64)
}

fn u64_to_ft(val: u64) -> FILETIME {
    FILETIME {
        dw_low_date_time: val as u32,
        dw_high_date_time: (val >> 32) as u32,
    }
}

unsafe fn now_local_st() -> SYSTEMTIME {
    let mut st: SYSTEMTIME = mem::zeroed();
    GetLocalTime(&mut st);
    st
}

unsafe fn st_to_ft(st: &SYSTEMTIME) -> Option<u64> {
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

unsafe fn ft_to_st(val: u64) -> Option<SYSTEMTIME> {
    let ft = u64_to_ft(val);
    let mut st: SYSTEMTIME = mem::zeroed();
    if FileTimeToSystemTime(&ft, &mut st) == 0 {
        None
    } else {
        Some(st)
    }
}

unsafe fn now_local_ft() -> u64 {
    let st = now_local_st();
    st_to_ft(&st).unwrap_or(0)
}

fn now_hms() -> String {
    let st = unsafe { now_local_st() };
    format!("{:02}:{:02}:{:02}", st.w_hour, st.w_minute, st.w_second)
}

fn format_duration(total_secs: u64) -> String {
    let h = total_secs / 3600;
    let m = (total_secs % 3600) / 60;
    let s = total_secs % 60;
    format!("{:02}:{:02}:{:02}", h, m, s)
}

fn format_target_label(now_st: &SYSTEMTIME, now_ft: u64, target_st: &SYSTEMTIME) -> String {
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

fn set_last_event(text: String) {
    let mut guard = LAST_EVENT.lock().unwrap_or_else(|e| e.into_inner());
    *guard = text;
}

fn get_last_event() -> String {
    let guard = LAST_EVENT.lock().unwrap_or_else(|e| e.into_inner());
    if guard.is_empty() {
        "无".to_string()
    } else {
        guard.clone()
    }
}

fn set_sched_target_text(text: String) {
    let mut guard = SCHED_TARGET_TEXT.lock().unwrap_or_else(|e| e.into_inner());
    *guard = text;
}

fn get_sched_target_text() -> String {
    let guard = SCHED_TARGET_TEXT.lock().unwrap_or_else(|e| e.into_inner());
    guard.clone()
}

fn set_muted_device_id(id: Option<String>) {
    let mut guard = MUTED_DEVICE_ID.lock().unwrap_or_else(|e| e.into_inner());
    *guard = id;
}

fn get_muted_device_id() -> Option<String> {
    let guard = MUTED_DEVICE_ID.lock().unwrap_or_else(|e| e.into_inner());
    guard.clone()
}

fn set_pending_unmute_reason(reason: &str) {
    let mut guard = PENDING_UNMUTE_REASON.lock().unwrap_or_else(|e| e.into_inner());
    guard.clear();
    guard.push_str(reason);
}

fn get_pending_unmute_reason() -> String {
    let guard = PENDING_UNMUTE_REASON.lock().unwrap_or_else(|e| e.into_inner());
    if guard.is_empty() {
        "屏幕已点亮，自动恢复声音".to_string()
    } else {
        guard.clone()
    }
}

fn format_audio_err(prefix: &str, hr: i32) -> String {
    if hr == HRESULT_ERROR_NOT_FOUND {
        format!("{}：未找到默认播放设备（0x{:08X}）", prefix, hr as u32)
    } else {
        format!("{}（0x{:08X}）", prefix, hr as u32)
    }
}

fn mute_status_text() -> &'static str {
    if UNMUTE_PENDING.load(Ordering::SeqCst) {
        "待恢复声音（等待设备就绪）"
    } else if MUTED_BY_APP.load(Ordering::SeqCst) {
        "静音中（亮屏后自动恢复）"
    } else if MUTE_ON_SCREEN_OFF.load(Ordering::SeqCst) {
        "已开启（点击关屏时静音）"
    } else {
        "已关闭"
    }
}

fn refresh_status_label() {
    let lbl = STATUS_LABEL.load(Ordering::SeqCst) as HWND;
    if lbl.is_null() {
        return;
    }
    let sleep_txt = if PREVENT_SLEEP.load(Ordering::SeqCst) {
        "已开启（后台任务正常跑）"
    } else {
        "已关闭"
    };
    let shut_txt = if PREVENT_SHUTDOWN.load(Ordering::SeqCst) {
        "已开启（关机时会拦截并提示）"
    } else {
        "已关闭"
    };
    let text = format!(
        "• 禁止休眠 / 睡眠：{}\r\n• 禁止关机 / 重启：{}\r\n• 关屏自动静音：{}\r\n最近记录：{}",
        sleep_txt,
        shut_txt,
        mute_status_text(),
        get_last_event(),
    );
    let wide = to_wide(&text);
    unsafe {
        SetWindowTextW(lbl, wide.as_ptr());
    }
}

unsafe fn set_ctrl_text(hwnd: HWND, text: &str) {
    if !hwnd.is_null() {
        let wide = to_wide(text);
        SetWindowTextW(hwnd, wide.as_ptr());
    }
}

unsafe fn read_edit_num(hwnd: HWND) -> EditNum {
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

unsafe fn warn_box(hwnd: HWND, text: &str) {
    let msg = to_wide(text);
    let cap = to_wide("保持清醒");
    MessageBoxW(hwnd, msg.as_ptr(), cap.as_ptr(), MB_OK | MB_ICONWARNING);
}

// 电源方案显示器超时临时修改与还原（用于让系统真正切断背光 D3）
unsafe fn set_temp_display_timeout_1s() -> bool {
    let existing = {
        let guard = DISPLAY_TIMEOUT_BACKUP
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        *guard
    };

    let backup = match existing {
        Some(b) => b,
        None => {
            let mut active_ptr: *mut GUID = ptr::null_mut();
            if PowerGetActiveScheme(ptr::null_mut(), &mut active_ptr) != ERROR_SUCCESS
                || active_ptr.is_null()
            {
                return false;
            }
            let scheme_guid = *active_ptr;
            LocalFree(active_ptr as *mut c_void);

            let mut ac_seconds = 0u32;
            let mut dc_seconds = 0u32;
            if PowerReadACValueIndex(
                ptr::null_mut(),
                &scheme_guid,
                &GUID_VIDEO_SUBGROUP,
                &GUID_VIDEO_POWERDOWN_TIMEOUT,
                &mut ac_seconds,
            ) != ERROR_SUCCESS
            {
                return false;
            }
            if PowerReadDCValueIndex(
                ptr::null_mut(),
                &scheme_guid,
                &GUID_VIDEO_SUBGROUP,
                &GUID_VIDEO_POWERDOWN_TIMEOUT,
                &mut dc_seconds,
            ) != ERROR_SUCCESS
            {
                return false;
            }

            DisplayTimeoutBackup {
                scheme_guid,
                ac_seconds,
                dc_seconds,
            }
        }
    };

    if PowerWriteACValueIndex(
        ptr::null_mut(),
        &backup.scheme_guid,
        &GUID_VIDEO_SUBGROUP,
        &GUID_VIDEO_POWERDOWN_TIMEOUT,
        1,
    ) != ERROR_SUCCESS
    {
        return false;
    }
    if PowerWriteDCValueIndex(
        ptr::null_mut(),
        &backup.scheme_guid,
        &GUID_VIDEO_SUBGROUP,
        &GUID_VIDEO_POWERDOWN_TIMEOUT,
        1,
    ) != ERROR_SUCCESS
    {
        let _ = PowerWriteACValueIndex(
            ptr::null_mut(),
            &backup.scheme_guid,
            &GUID_VIDEO_SUBGROUP,
            &GUID_VIDEO_POWERDOWN_TIMEOUT,
            backup.ac_seconds,
        );
        return false;
    }

    if PowerSetActiveScheme(ptr::null_mut(), &backup.scheme_guid) != ERROR_SUCCESS {
        let _ = PowerWriteACValueIndex(
            ptr::null_mut(),
            &backup.scheme_guid,
            &GUID_VIDEO_SUBGROUP,
            &GUID_VIDEO_POWERDOWN_TIMEOUT,
            backup.ac_seconds,
        );
        let _ = PowerWriteDCValueIndex(
            ptr::null_mut(),
            &backup.scheme_guid,
            &GUID_VIDEO_SUBGROUP,
            &GUID_VIDEO_POWERDOWN_TIMEOUT,
            backup.dc_seconds,
        );
        return false;
    }

    let mut guard = DISPLAY_TIMEOUT_BACKUP
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    *guard = Some(backup);
    true
}

unsafe fn restore_display_timeout() {
    let backup = {
        let mut guard = DISPLAY_TIMEOUT_BACKUP
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        guard.take()
    };
    if let Some(b) = backup {
        let _ = PowerWriteACValueIndex(
            ptr::null_mut(),
            &b.scheme_guid,
            &GUID_VIDEO_SUBGROUP,
            &GUID_VIDEO_POWERDOWN_TIMEOUT,
            b.ac_seconds,
        );
        let _ = PowerWriteDCValueIndex(
            ptr::null_mut(),
            &b.scheme_guid,
            &GUID_VIDEO_SUBGROUP,
            &GUID_VIDEO_POWERDOWN_TIMEOUT,
            b.dc_seconds,
        );
        let _ = PowerSetActiveScheme(ptr::null_mut(), &b.scheme_guid);
    }
}

// Core Audio COM 静音控制
unsafe fn com_release(obj: *mut c_void) {
    if !obj.is_null() {
        let vtbl = *(obj as *const *const *const c_void);
        let release: unsafe extern "system" fn(*mut c_void) -> u32 =
            mem::transmute(*vtbl.add(2));
        release(obj);
    }
}

unsafe fn get_device_id(device: *mut c_void) -> Option<String> {
    let mut id_ptr: *mut u16 = ptr::null_mut();
    let dev_vtbl = *(device as *const *const *const c_void);
    let get_id: unsafe extern "system" fn(*mut c_void, *mut *mut u16) -> i32 =
        mem::transmute(*dev_vtbl.add(5));
    if get_id(device, &mut id_ptr) < 0 || id_ptr.is_null() {
        return None;
    }
    let mut len = 0usize;
    while len < 4096 && *id_ptr.add(len) != 0 {
        len += 1;
    }
    let id = String::from_utf16_lossy(std::slice::from_raw_parts(id_ptr, len));
    CoTaskMemFree(id_ptr as *mut c_void);
    if id.is_empty() {
        None
    } else {
        Some(id)
    }
}

unsafe fn get_device_state(device: *mut c_void) -> Result<u32, i32> {
    let mut state: u32 = 0;
    let dev_vtbl = *(device as *const *const *const c_void);
    let get_state: unsafe extern "system" fn(*mut c_void, *mut u32) -> i32 =
        mem::transmute(*dev_vtbl.add(6));
    let hr = get_state(device, &mut state);
    if hr < 0 {
        Err(hr)
    } else {
        Ok(state)
    }
}

unsafe fn with_endpoint_volume<F, R>(device_id: Option<&str>, f: F) -> Result<R, i32>
where
    F: FnOnce(*mut c_void, *mut c_void) -> Result<R, i32>,
{
    let mut enumerator: *mut c_void = ptr::null_mut();
    let hr = CoCreateInstance(
        &CLSID_MMDEVICE_ENUMERATOR,
        ptr::null_mut(),
        CLSCTX_INPROC_SERVER,
        &IID_IMMDEVICE_ENUMERATOR,
        &mut enumerator,
    );
    if hr < 0 || enumerator.is_null() {
        return Err(hr);
    }

    let mut device: *mut c_void = ptr::null_mut();
    let enum_vtbl = *(enumerator as *const *const *const c_void);
    let hr_dev = match device_id {
        Some(id) => {
            let wide_id = to_wide(id);
            let get_device: unsafe extern "system" fn(
                *mut c_void,
                *const u16,
                *mut *mut c_void,
            ) -> i32 = mem::transmute(*enum_vtbl.add(5));
            get_device(enumerator, wide_id.as_ptr(), &mut device)
        }
        None => {
            let get_default: unsafe extern "system" fn(
                *mut c_void,
                u32,
                u32,
                *mut *mut c_void,
            ) -> i32 = mem::transmute(*enum_vtbl.add(4));
            get_default(enumerator, E_RENDER, E_CONSOLE, &mut device)
        }
    };
    if hr_dev < 0 || device.is_null() {
        com_release(enumerator);
        return Err(hr_dev);
    }

    let mut volume: *mut c_void = ptr::null_mut();
    let dev_vtbl = *(device as *const *const *const c_void);
    let activate: unsafe extern "system" fn(
        *mut c_void,
        *const GUID,
        u32,
        *mut c_void,
        *mut *mut c_void,
    ) -> i32 = mem::transmute(*dev_vtbl.add(3));
    let hr_act = activate(
        device,
        &IID_IAUDIO_ENDPOINT_VOLUME,
        CLSCTX_ALL,
        ptr::null_mut(),
        &mut volume,
    );
    if hr_act < 0 || volume.is_null() {
        com_release(device);
        com_release(enumerator);
        return Err(hr_act);
    }

    let result = f(device, volume);
    com_release(volume);
    com_release(device);
    com_release(enumerator);
    result
}

unsafe fn mute_for_screen_off(hwnd: HWND) -> bool {
    if !MUTE_ON_SCREEN_OFF.load(Ordering::SeqCst) {
        return false;
    }
    KillTimer(hwnd, TIMER_UNMUTE_RETRY);
    if MUTED_BY_APP.load(Ordering::SeqCst) && !UNMUTE_PENDING.load(Ordering::SeqCst) {
        return true;
    }

    let prev_pending = UNMUTE_PENDING.load(Ordering::SeqCst);
    let prev_id = get_muted_device_id();
    match with_endpoint_volume(None, |device, vol| {
        let mut muted: i32 = 0;
        let vtbl = *(vol as *const *const *const c_void);
        let get_mute: unsafe extern "system" fn(*mut c_void, *mut i32) -> i32 =
            mem::transmute(*vtbl.add(15));
        let hr = get_mute(vol, &mut muted);
        if hr < 0 {
            return Err(hr);
        }
        let dev_id = get_device_id(device);
        if muted != 0 {
            return Ok((false, dev_id));
        }
        let set_mute: unsafe extern "system" fn(*mut c_void, i32, *const GUID) -> i32 =
            mem::transmute(*vtbl.add(14));
        let hr_set = set_mute(vol, 1, &GUID_NULL);
        if hr_set < 0 {
            return Err(hr_set);
        }
        Ok((true, dev_id))
    }) {
        Ok((true, dev_id)) => {
            MUTED_BY_APP.store(true, Ordering::SeqCst);
            UNMUTE_PENDING.store(false, Ordering::SeqCst);
            UNMUTE_RETRY_COUNT.store(0, Ordering::SeqCst);
            set_muted_device_id(dev_id);
            true
        }
        Ok((false, dev_id)) => {
            if prev_pending && prev_id.is_some() && prev_id == dev_id {
                UNMUTE_PENDING.store(false, Ordering::SeqCst);
                UNMUTE_RETRY_COUNT.store(0, Ordering::SeqCst);
                true
            } else {
                // 关屏前本来就静音，亮屏时不误开声音
                if prev_pending {
                    MUTED_BY_APP.store(false, Ordering::SeqCst);
                    UNMUTE_PENDING.store(false, Ordering::SeqCst);
                    UNMUTE_RETRY_COUNT.store(0, Ordering::SeqCst);
                    set_muted_device_id(None);
                }
                false
            }
        }
        Err(hr) => {
            set_last_event(format!("{} {}", now_hms(), format_audio_err("自动静音失败", hr)));
            false
        }
    }
}

unsafe fn restore_mute_if_needed(hwnd: HWND, reason: &str, mode: UnmuteMode) {
    if !MUTED_BY_APP.load(Ordering::SeqCst) {
        return;
    }

    let saved_id = get_muted_device_id();
    let res = with_endpoint_volume(saved_id.as_deref(), |device, vol| {
        if saved_id.is_some() {
            let state = get_device_state(device)?;
            if state != DEVICE_STATE_ACTIVE {
                return Err(HRESULT_ERROR_NOT_FOUND);
            }
        }
        let vtbl = *(vol as *const *const *const c_void);
        let set_mute: unsafe extern "system" fn(*mut c_void, i32, *const GUID) -> i32 =
            mem::transmute(*vtbl.add(14));
        let hr = set_mute(vol, 0, &GUID_NULL);
        if hr < 0 {
            Err(hr)
        } else {
            Ok(())
        }
    });

    match res {
        Ok(()) => {
            KillTimer(hwnd, TIMER_UNMUTE_RETRY);
            MUTED_BY_APP.store(false, Ordering::SeqCst);
            UNMUTE_PENDING.store(false, Ordering::SeqCst);
            let tries = UNMUTE_RETRY_COUNT.swap(0, Ordering::SeqCst);
            set_muted_device_id(None);
            if tries > 0 {
                set_last_event(format!("{} {}（等待设备重试 {} 次）", now_hms(), reason, tries));
            } else {
                set_last_event(format!("{} {}", now_hms(), reason));
            }
        }
        Err(hr) => match mode {
            UnmuteMode::AutoRetry => {
                set_pending_unmute_reason(reason);
                UNMUTE_PENDING.store(true, Ordering::SeqCst);
                let attempt = UNMUTE_RETRY_COUNT.fetch_add(1, Ordering::SeqCst) + 1;
                if attempt <= MAX_UNMUTE_RETRIES {
                    SetTimer(hwnd, TIMER_UNMUTE_RETRY, UNMUTE_RETRY_MS, ptr::null());
                    set_last_event(format!(
                        "{} 恢复声音等待设备就绪（{}/{}，0x{:08X}）",
                        now_hms(),
                        attempt,
                        MAX_UNMUTE_RETRIES,
                        hr as u32
                    ));
                } else {
                    KillTimer(hwnd, TIMER_UNMUTE_RETRY);
                    set_last_event(format!("{} {}", now_hms(), format_audio_err("恢复声音失败", hr)));
                }
            }
            UnmuteMode::FinalBestEffort => {
                KillTimer(hwnd, TIMER_UNMUTE_RETRY);
                MUTED_BY_APP.store(false, Ordering::SeqCst);
                UNMUTE_PENDING.store(false, Ordering::SeqCst);
                UNMUTE_RETRY_COUNT.store(0, Ordering::SeqCst);
                set_muted_device_id(None);
                set_last_event(format!("{} {}", now_hms(), format_audio_err("恢复声音失败", hr)));
            }
        },
    }
    refresh_status_label();
}

// 托盘与窗口操作
unsafe fn build_notify_data(hwnd: HWND) -> NOTIFYICONDATAW {
    let mut nid: NOTIFYICONDATAW = mem::zeroed();
    nid.cb_size = mem::size_of::<NOTIFYICONDATAW>() as u32;
    nid.h_wnd = hwnd;
    nid.u_id = TRAY_ICON_ID;
    nid
}

fn remaining_shutdown_secs() -> Option<u64> {
    let target = SHUTDOWN_TARGET_FT.load(Ordering::SeqCst);
    if target == 0 {
        return None;
    }
    let now = unsafe { now_local_ft() };
    if now >= target {
        Some(0)
    } else {
        Some((target - now + TICKS_PER_SEC - 1) / TICKS_PER_SEC)
    }
}

fn tray_tooltip_text() -> String {
    let s = if PREVENT_SLEEP.load(Ordering::SeqCst) {
        "开"
    } else {
        "关"
    };
    let g = if PREVENT_SHUTDOWN.load(Ordering::SeqCst) {
        "开"
    } else {
        "关"
    };
    match remaining_shutdown_secs() {
        Some(secs) => format!(
            "保持清醒 | 防休眠:{} 防关机:{} | 关机:{}",
            s,
            g,
            format_duration(secs)
        ),
        None => format!("保持清醒 | 防休眠:{} 防关机:{}", s, g),
    }
}

unsafe fn add_tray_icon(hwnd: HWND) {
    let mut nid = build_notify_data(hwnd);
    nid.u_flags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
    nid.u_callback_message = WM_TRAYICON;
    nid.h_icon = TRAY_ICON.load(Ordering::SeqCst) as HICON;
    write_wide_fixed(&mut nid.sz_tip, &tray_tooltip_text());
    Shell_NotifyIconW(NIM_ADD, &nid);
}

unsafe fn update_tray_tooltip(hwnd: HWND) {
    let mut nid = build_notify_data(hwnd);
    nid.u_flags = NIF_TIP;
    write_wide_fixed(&mut nid.sz_tip, &tray_tooltip_text());
    Shell_NotifyIconW(NIM_MODIFY, &nid);
}

unsafe fn remove_tray_icon(hwnd: HWND) {
    let nid = build_notify_data(hwnd);
    Shell_NotifyIconW(NIM_DELETE, &nid);
}

unsafe fn hide_to_tray(hwnd: HWND) {
    ShowWindow(hwnd, SW_HIDE);
}

unsafe fn restore_from_tray(hwnd: HWND) {
    if IsIconic(hwnd) != 0 {
        ShowWindow(hwnd, SW_RESTORE);
    } else {
        ShowWindow(hwnd, SW_SHOW);
    }
    SetForegroundWindow(hwnd);
}

unsafe fn set_checkbox_ui(hwnd: HWND, checked: bool) {
    if !hwnd.is_null() {
        SendMessageW(
            hwnd,
            BM_SETCHECK,
            if checked { BST_CHECKED } else { BST_UNCHECKED },
            0,
        );
    }
}

// 电源守护逻辑
unsafe fn set_system_power_request(enable: bool) {
    if enable {
        let mut req = SYSTEM_POWER_REQ.load(Ordering::SeqCst) as HANDLE;
        if req.is_null() || req == INVALID_HANDLE_VALUE {
            let reason = to_wide("保持清醒正在保护后台任务运行");
            let ctx = REASON_CONTEXT {
                version: POWER_REQUEST_CONTEXT_VERSION,
                flags: POWER_REQUEST_CONTEXT_SIMPLE_STRING,
                simple_reason_string: reason.as_ptr(),
            };
            req = PowerCreateRequest(&ctx);
            if !req.is_null() && req != INVALID_HANDLE_VALUE {
                SYSTEM_POWER_REQ.store(req as isize, Ordering::SeqCst);
            } else {
                return;
            }
        }
        PowerSetRequest(req, POWER_REQUEST_SYSTEM_REQUIRED);
    } else {
        let req = SYSTEM_POWER_REQ.swap(0, Ordering::SeqCst) as HANDLE;
        if !req.is_null() && req != INVALID_HANDLE_VALUE {
            PowerClearRequest(req, POWER_REQUEST_SYSTEM_REQUIRED);
            CloseHandle(req);
        }
    }
}

unsafe fn apply_sleep_state(hwnd: HWND, enable: bool) -> bool {
    let flags = if enable {
        ES_CONTINUOUS | ES_SYSTEM_REQUIRED
    } else {
        ES_CONTINUOUS
    };
    let res = SetThreadExecutionState(flags);
    if res == 0 {
        set_last_event(format!("{} 调用防休眠 API 失败", now_hms()));
        set_checkbox_ui(
            CHK_SLEEP_HWND.load(Ordering::SeqCst) as HWND,
            PREVENT_SLEEP.load(Ordering::SeqCst),
        );
        refresh_status_label();
        return false;
    }

    set_system_power_request(enable);
    PREVENT_SLEEP.store(enable, Ordering::SeqCst);
    set_checkbox_ui(CHK_SLEEP_HWND.load(Ordering::SeqCst) as HWND, enable);
    update_tray_tooltip(hwnd);
    refresh_status_label();
    true
}

unsafe fn apply_shutdown_state(hwnd: HWND, enable: bool) -> bool {
    if enable {
        let reason = to_wide(SHUTDOWN_REASON);
        if ShutdownBlockReasonCreate(hwnd, reason.as_ptr()) == 0 {
            set_last_event(format!("{} 注册关机拦截失败", now_hms()));
            set_checkbox_ui(
                CHK_SHUTDOWN_HWND.load(Ordering::SeqCst) as HWND,
                PREVENT_SHUTDOWN.load(Ordering::SeqCst),
            );
            refresh_status_label();
            return false;
        }
    } else {
        ShutdownBlockReasonDestroy(hwnd);
    }

    PREVENT_SHUTDOWN.store(enable, Ordering::SeqCst);
    set_checkbox_ui(CHK_SHUTDOWN_HWND.load(Ordering::SeqCst) as HWND, enable);
    update_tray_tooltip(hwnd);
    refresh_status_label();
    true
}

unsafe fn trigger_screen_off(hwnd: HWND) {
    KillTimer(hwnd, TIMER_SCREEN_OFF);
    KillTimer(hwnd, TIMER_SCREEN_OFF_VERIFY);
    let muted_now = mute_for_screen_off(hwnd);
    SCREEN_SAW_OFF.store(false, Ordering::SeqCst);
    SCREEN_OFF_VERIFY_STAGE.store(0, Ordering::SeqCst);
    SCREEN_OFF_TRIGGER_TICK.store(GetTickCount64(), Ordering::SeqCst);

    if muted_now {
        set_last_event(format!("{} 1 秒后关闭屏幕（已自动静音，请松开鼠标/键盘）", now_hms()));
    } else {
        set_last_event(format!("{} 1 秒后关闭屏幕（请松开鼠标/键盘）", now_hms()));
    }
    refresh_status_label();
    SetTimer(hwnd, TIMER_SCREEN_OFF, 1200, ptr::null());
}

unsafe fn on_screen_off_timer(hwnd: HWND) {
    KillTimer(hwnd, TIMER_SCREEN_OFF);
    if SCREEN_SAW_OFF.load(Ordering::SeqCst) {
        return;
    }

    // 优先通过系统电源空闲息屏管线关闭显示器（最容易彻底熄灭背光 D3）
    if set_temp_display_timeout_1s() {
        SCREEN_OFF_VERIFY_STAGE.store(1, Ordering::SeqCst);
        SetTimer(hwnd, TIMER_SCREEN_OFF_VERIFY, 4500, ptr::null());
    } else {
        // 若电源方案修改受限，直接调用窗口默认系统命令关闭显示器
        SCREEN_OFF_VERIFY_STAGE.store(2, Ordering::SeqCst);
        DefWindowProcW(hwnd, WM_SYSCOMMAND, SC_MONITORPOWER, 2);
        SetTimer(hwnd, TIMER_SCREEN_OFF_VERIFY, 3500, ptr::null());
    }
}

unsafe fn on_screen_off_verify_timer(hwnd: HWND) {
    KillTimer(hwnd, TIMER_SCREEN_OFF_VERIFY);
    if SCREEN_SAW_OFF.load(Ordering::SeqCst) {
        SCREEN_OFF_VERIFY_STAGE.store(0, Ordering::SeqCst);
        return;
    }

    let stage = SCREEN_OFF_VERIFY_STAGE.load(Ordering::SeqCst);
    if stage == 1 {
        // 4.5 秒后背光仍未熄灭，先还原原息屏时间并改用系统命令兜底
        restore_display_timeout();
        SCREEN_OFF_VERIFY_STAGE.store(2, Ordering::SeqCst);
        DefWindowProcW(hwnd, WM_SYSCOMMAND, SC_MONITORPOWER, 2);
        SetTimer(hwnd, TIMER_SCREEN_OFF_VERIFY, 3500, ptr::null());
    } else if stage == 2 {
        SCREEN_OFF_VERIFY_STAGE.store(0, Ordering::SeqCst);
        set_last_event(format!(
            "{} 屏幕未彻底熄灭（可能有视频/网页阻止息屏，或显示器不支持断背光）",
            now_hms()
        ));
        refresh_status_label();
    }
}

// 定时关机逻辑
unsafe fn sync_sched_controls() {
    let active = SHUTDOWN_TARGET_FT.load(Ordering::SeqCst) != 0;
    let mode = SCHED_MODE.load(Ordering::SeqCst);

    let r_cd = RADIO_CD_HWND.load(Ordering::SeqCst) as HWND;
    let r_at = RADIO_AT_HWND.load(Ordering::SeqCst) as HWND;
    let e_cd_h = EDIT_CD_HOUR_HWND.load(Ordering::SeqCst) as HWND;
    let e_cd_m = EDIT_CD_MIN_HWND.load(Ordering::SeqCst) as HWND;
    let e_at_h = EDIT_AT_HOUR_HWND.load(Ordering::SeqCst) as HWND;
    let e_at_m = EDIT_AT_MIN_HWND.load(Ordering::SeqCst) as HWND;
    let b_start = BTN_SCHED_START_HWND.load(Ordering::SeqCst) as HWND;
    let b_cancel = BTN_SCHED_CANCEL_HWND.load(Ordering::SeqCst) as HWND;

    set_checkbox_ui(r_cd, mode == 0);
    set_checkbox_ui(r_at, mode == 1);

    EnableWindow(r_cd, if active { 0 } else { 1 });
    EnableWindow(r_at, if active { 0 } else { 1 });
    EnableWindow(e_cd_h, if !active && mode == 0 { 1 } else { 0 });
    EnableWindow(e_cd_m, if !active && mode == 0 { 1 } else { 0 });
    EnableWindow(e_at_h, if !active && mode == 1 { 1 } else { 0 });
    EnableWindow(e_at_m, if !active && mode == 1 { 1 } else { 0 });
    EnableWindow(b_start, if active { 0 } else { 1 });
    EnableWindow(b_cancel, if active { 1 } else { 0 });
}

unsafe fn update_sched_status_label() {
    let lbl = LBL_SCHED_STATUS_HWND.load(Ordering::SeqCst) as HWND;
    match remaining_shutdown_secs() {
        Some(secs) => {
            let text = format!(
                "剩余 {}（将于 {} 关机）",
                format_duration(secs),
                get_sched_target_text()
            );
            set_ctrl_text(lbl, &text);
        }
        None => {
            set_ctrl_text(lbl, "未设置定时关机");
        }
    }
}

unsafe fn start_scheduled_shutdown(hwnd: HWND) {
    let now_st = now_local_st();
    let now_ft = match st_to_ft(&now_st) {
        Some(v) => v,
        None => {
            warn_box(hwnd, "获取系统时间失败，无法启动定时关机。");
            return;
        }
    };

    let target_ft = if SCHED_MODE.load(Ordering::SeqCst) == 0 {
        let hours = match read_edit_num(EDIT_CD_HOUR_HWND.load(Ordering::SeqCst) as HWND) {
            EditNum::Empty => 0,
            EditNum::Value(v) => v,
            EditNum::Invalid => {
                warn_box(hwnd, "倒计时小时数无效。");
                return;
            }
        };
        let mins = match read_edit_num(EDIT_CD_MIN_HWND.load(Ordering::SeqCst) as HWND) {
            EditNum::Empty => 0,
            EditNum::Value(v) => v,
            EditNum::Invalid => {
                warn_box(hwnd, "倒计时分钟数无效。");
                return;
            }
        };
        let total_mins = (hours as u64).saturating_mul(60).saturating_add(mins as u64);
        if total_mins == 0 {
            warn_box(hwnd, "请设置大于 0 的倒计时（小时或分钟）。");
            return;
        }
        if total_mins > MAX_COUNTDOWN_MINS {
            warn_box(hwnd, "倒计时最长支持 720 小时（30 天）。");
            return;
        }
        now_ft.saturating_add(total_mins * 60 * TICKS_PER_SEC)
    } else {
        let hh = match read_edit_num(EDIT_AT_HOUR_HWND.load(Ordering::SeqCst) as HWND) {
            EditNum::Value(v) if v <= 23 => v,
            _ => {
                warn_box(hwnd, "请输入有效的目标小时（0–23）。");
                return;
            }
        };
        let mm = match read_edit_num(EDIT_AT_MIN_HWND.load(Ordering::SeqCst) as HWND) {
            EditNum::Empty => 0,
            EditNum::Value(v) if v <= 59 => v,
            _ => {
                warn_box(hwnd, "请输入有效的目标分钟（0–59）。");
                return;
            }
        };
        let mut target_st = now_st;
        target_st.w_hour = hh as u16;
        target_st.w_minute = mm as u16;
        target_st.w_second = 0;
        target_st.w_milliseconds = 0;
        let mut ft = match st_to_ft(&target_st) {
            Some(v) => v,
            None => {
                warn_box(hwnd, "目标时间转换失败。");
                return;
            }
        };
        if ft <= now_ft {
            ft = ft.saturating_add(TICKS_PER_DAY);
        }
        ft
    };

    let target_label = ft_to_st(target_ft)
        .map(|st| format_target_label(&now_st, now_ft, &st))
        .unwrap_or_else(|| "设定时间".to_string());

    SHUTDOWN_TARGET_FT.store(target_ft, Ordering::SeqCst);
    LAST_TOOLTIP_MIN.store(u64::MAX, Ordering::SeqCst);
    set_sched_target_text(target_label.clone());
    SetTimer(hwnd, TIMER_SHUTDOWN_TICK, 1000, ptr::null());
    sync_sched_controls();
    update_sched_status_label();
    set_last_event(format!("{} 已设定定时关机（{}）", now_hms(), target_label));
    update_tray_tooltip(hwnd);
    refresh_status_label();
}

unsafe fn cancel_scheduled_shutdown(hwnd: HWND, event_note: &str) {
    KillTimer(hwnd, TIMER_SHUTDOWN_TICK);
    SHUTDOWN_TARGET_FT.store(0, Ordering::SeqCst);
    LAST_TOOLTIP_MIN.store(u64::MAX, Ordering::SeqCst);
    set_sched_target_text(String::new());
    sync_sched_controls();
    update_sched_status_label();
    if !event_note.is_empty() {
        set_last_event(format!("{} {}", now_hms(), event_note));
    }
    update_tray_tooltip(hwnd);
    refresh_status_label();
}

unsafe fn enable_shutdown_privilege() -> Result<(), u32> {
    let mut token: HANDLE = ptr::null_mut();
    if OpenProcessToken(
        GetCurrentProcess(),
        TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY,
        &mut token,
    ) == 0
    {
        return Err(GetLastError());
    }

    let mut luid = LUID {
        low_part: 0,
        high_part: 0,
    };
    let priv_name = to_wide("SeShutdownPrivilege");
    if LookupPrivilegeValueW(ptr::null(), priv_name.as_ptr(), &mut luid) == 0 {
        let err = GetLastError();
        CloseHandle(token);
        return Err(err);
    }

    let tp = TOKEN_PRIVILEGES {
        privilege_count: 1,
        privileges: [LUID_AND_ATTRIBUTES {
            luid,
            attributes: SE_PRIVILEGE_ENABLED,
        }],
    };
    let ok = AdjustTokenPrivileges(token, 0, &tp, 0, ptr::null_mut(), ptr::null_mut());
    let err = GetLastError();
    CloseHandle(token);
    if ok == 0 || err != ERROR_SUCCESS {
        return Err(err);
    }
    Ok(())
}

unsafe fn execute_scheduled_shutdown(hwnd: HWND) {
    KillTimer(hwnd, TIMER_SHUTDOWN_TICK);
    SHUTDOWN_TARGET_FT.store(0, Ordering::SeqCst);
    LAST_TOOLTIP_MIN.store(u64::MAX, Ordering::SeqCst);
    set_sched_target_text(String::new());
    sync_sched_controls();
    update_sched_status_label();

    // 关机前先还原显示器超时和本软件触发的静音
    restore_display_timeout();
    restore_mute_if_needed(hwnd, "定时关机前自动恢复声音", UnmuteMode::FinalBestEffort);

    // 临时解除自身的防关机拦截，避免拦住自己的定时关机
    let had_block = PREVENT_SHUTDOWN.load(Ordering::SeqCst);
    ALLOW_SELF_SHUTDOWN.store(true, Ordering::SeqCst);
    if had_block {
        ShutdownBlockReasonDestroy(hwnd);
        PREVENT_SHUTDOWN.store(false, Ordering::SeqCst);
    }

    let priv_res = enable_shutdown_privilege();
    let call_err = match priv_res {
        Ok(()) => {
            let reason =
                SHTDN_REASON_MAJOR_OTHER | SHTDN_REASON_MINOR_OTHER | SHTDN_REASON_FLAG_PLANNED;
            if ExitWindowsEx(EWX_POWEROFF | EWX_FORCEIFHUNG, reason) != 0 {
                None
            } else {
                Some(GetLastError())
            }
        }
        Err(e) => Some(e),
    };

    if let Some(err) = call_err {
        ALLOW_SELF_SHUTDOWN.store(false, Ordering::SeqCst);
        if had_block {
            apply_shutdown_state(hwnd, true);
        }
        let msg = format!("定时关机执行失败（错误码 {}，可尝试管理员运行）", err);
        set_last_event(format!("{} {}", now_hms(), msg));
        update_tray_tooltip(hwnd);
        refresh_status_label();
        warn_box(hwnd, &msg);
    }
}

unsafe fn on_shutdown_timer_tick(hwnd: HWND) {
    let target = SHUTDOWN_TARGET_FT.load(Ordering::SeqCst);
    if target == 0 {
        KillTimer(hwnd, TIMER_SHUTDOWN_TICK);
        return;
    }

    let now = now_local_ft();
    if now >= target {
        let overdue_secs = (now - target) / TICKS_PER_SEC;
        if overdue_secs > OVERDUE_CANCEL_SECS {
            cancel_scheduled_shutdown(hwnd, "定时关机已过期超过 5 分钟，已自动取消以防误关");
        } else {
            execute_scheduled_shutdown(hwnd);
        }
        return;
    }

    let rem_secs = (target - now + TICKS_PER_SEC - 1) / TICKS_PER_SEC;
    update_sched_status_label();
    let rem_min = rem_secs / 60;
    if LAST_TOOLTIP_MIN.swap(rem_min, Ordering::SeqCst) != rem_min {
        update_tray_tooltip(hwnd);
    }
}

// 托盘菜单
unsafe fn show_tray_menu(hwnd: HWND) {
    let menu = CreatePopupMenu();
    if menu.is_null() {
        return;
    }

    let sleep_flags = MF_STRING
        | if PREVENT_SLEEP.load(Ordering::SeqCst) {
            MF_CHECKED
        } else {
            0
        };
    let shut_flags = MF_STRING
        | if PREVENT_SHUTDOWN.load(Ordering::SeqCst) {
            MF_CHECKED
        } else {
            0
        };
    let mute_flags = MF_STRING
        | if MUTE_ON_SCREEN_OFF.load(Ordering::SeqCst) {
            MF_CHECKED
        } else {
            0
        };

    let s_show = to_wide("显示主窗口");
    let s_sleep = to_wide("禁止休眠 / 睡眠");
    let s_shut = to_wide("禁止关机 / 重启");
    let s_mute = to_wide("关闭屏幕时自动静音");
    let s_off = to_wide("立即关闭屏幕");
    let s_exit = to_wide("退出并恢复默认睡眠");

    AppendMenuW(menu, MF_STRING, ID_MENU_SHOW, s_show.as_ptr());
    AppendMenuW(menu, MF_SEPARATOR, 0, ptr::null());
    AppendMenuW(menu, sleep_flags, ID_MENU_TOGGLE_SLEEP, s_sleep.as_ptr());
    AppendMenuW(menu, shut_flags, ID_MENU_TOGGLE_SHUTDOWN, s_shut.as_ptr());
    AppendMenuW(menu, mute_flags, ID_MENU_TOGGLE_MUTE_OFF, s_mute.as_ptr());
    AppendMenuW(menu, MF_STRING, ID_MENU_SCREEN_OFF, s_off.as_ptr());

    if let Some(secs) = remaining_shutdown_secs() {
        let s_cancel = to_wide(&format!("取消定时关机（剩余 {}）", format_duration(secs)));
        AppendMenuW(menu, MF_SEPARATOR, 0, ptr::null());
        AppendMenuW(menu, MF_STRING, ID_MENU_CANCEL_SCHED, s_cancel.as_ptr());
    }

    AppendMenuW(menu, MF_SEPARATOR, 0, ptr::null());
    AppendMenuW(menu, MF_STRING, ID_MENU_EXIT, s_exit.as_ptr());

    let mut pt = POINT { x: 0, y: 0 };
    GetCursorPos(&mut pt);
    SetForegroundWindow(hwnd);
    let cmd = TrackPopupMenu(
        menu,
        TPM_RIGHTBUTTON | TPM_BOTTOMALIGN | TPM_NONOTIFY | TPM_RETURNCMD,
        pt.x,
        pt.y,
        0,
        hwnd,
        ptr::null(),
    ) as usize;
    PostMessageW(hwnd, WM_NULL, 0, 0);
    DestroyMenu(menu);

    match cmd {
        ID_MENU_SHOW => restore_from_tray(hwnd),
        ID_MENU_TOGGLE_SLEEP => {
            let next = !PREVENT_SLEEP.load(Ordering::SeqCst);
            apply_sleep_state(hwnd, next);
        }
        ID_MENU_TOGGLE_SHUTDOWN => {
            let next = !PREVENT_SHUTDOWN.load(Ordering::SeqCst);
            apply_shutdown_state(hwnd, next);
        }
        ID_MENU_TOGGLE_MUTE_OFF => {
            let next = !MUTE_ON_SCREEN_OFF.load(Ordering::SeqCst);
            MUTE_ON_SCREEN_OFF.store(next, Ordering::SeqCst);
            set_checkbox_ui(CHK_MUTE_HWND.load(Ordering::SeqCst) as HWND, next);
            if !next {
                restore_mute_if_needed(
                    hwnd,
                    "已关闭关屏静音，自动恢复声音",
                    UnmuteMode::FinalBestEffort,
                );
            }
            refresh_status_label();
        }
        ID_MENU_SCREEN_OFF => trigger_screen_off(hwnd),
        ID_MENU_CANCEL_SCHED => cancel_scheduled_shutdown(hwnd, "已从托盘取消定时关机"),
        ID_MENU_EXIT => {
            DestroyWindow(hwnd);
        }
        _ => {}
    }
}

unsafe fn cleanup(hwnd: HWND) {
    KillTimer(hwnd, TIMER_SCREEN_OFF);
    KillTimer(hwnd, TIMER_SCREEN_OFF_VERIFY);
    KillTimer(hwnd, TIMER_SHUTDOWN_TICK);
    KillTimer(hwnd, TIMER_UNMUTE_RETRY);
    let pwr_h = POWER_NOTIFY_HANDLE.swap(0, Ordering::SeqCst) as HANDLE;
    if !pwr_h.is_null() {
        UnregisterPowerSettingNotification(pwr_h);
    }
    restore_display_timeout();
    restore_mute_if_needed(hwnd, "退出时自动恢复声音", UnmuteMode::FinalBestEffort);
    remove_tray_icon(hwnd);
    set_system_power_request(false);
    if PREVENT_SLEEP.swap(false, Ordering::SeqCst) {
        SetThreadExecutionState(ES_CONTINUOUS);
    }
    if PREVENT_SHUTDOWN.swap(false, Ordering::SeqCst) {
        ShutdownBlockReasonDestroy(hwnd);
    }
}

unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: u32,
    w_param: WPARAM,
    l_param: LPARAM,
) -> LRESULT {
    match msg {
        WM_CREATE => {
            let font_name = to_wide("Microsoft YaHei UI");
            let font = CreateFontW(
                -scale(14),
                0,
                0,
                0,
                400,
                0,
                0,
                0,
                DEFAULT_CHARSET,
                0,
                0,
                CLEARTYPE_QUALITY,
                0,
                font_name.as_ptr(),
            );
            FONT_HANDLE.store(font as isize, Ordering::SeqCst);

            let btn_cls = to_wide("BUTTON");
            let lbl_cls = to_wide("STATIC");
            let edit_cls = to_wide("EDIT");

            let chk_sleep_txt = to_wide("禁止休眠 / 睡眠（保持后台运行）");
            let chk_sleep = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                chk_sleep_txt.as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_AUTOCHECKBOX,
                scale(22),
                scale(16),
                scale(376),
                scale(26),
                hwnd,
                ID_CHK_SLEEP as HMENU,
                ptr::null_mut(),
                ptr::null_mut(),
            );
            CHK_SLEEP_HWND.store(chk_sleep as isize, Ordering::SeqCst);

            let chk_shut_txt = to_wide("禁止关机 / 重启（关机时拦截并提示）");
            let chk_shut = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                chk_shut_txt.as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_AUTOCHECKBOX,
                scale(22),
                scale(46),
                scale(376),
                scale(26),
                hwnd,
                ID_CHK_SHUTDOWN as HMENU,
                ptr::null_mut(),
                ptr::null_mut(),
            );
            CHK_SHUTDOWN_HWND.store(chk_shut as isize, Ordering::SeqCst);

            let chk_mute_txt = to_wide("关闭屏幕时自动静音（亮屏自动恢复）");
            let chk_mute = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                chk_mute_txt.as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_AUTOCHECKBOX,
                scale(22),
                scale(76),
                scale(376),
                scale(26),
                hwnd,
                ID_CHK_MUTE_OFF as HMENU,
                ptr::null_mut(),
                ptr::null_mut(),
            );
            CHK_MUTE_HWND.store(chk_mute as isize, Ordering::SeqCst);

            let btn_off_txt = to_wide("立即关闭屏幕");
            let btn_off = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                btn_off_txt.as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_PUSHBUTTON,
                scale(20),
                scale(112),
                scale(380),
                scale(38),
                hwnd,
                ID_BTN_SCREEN_OFF as HMENU,
                ptr::null_mut(),
                ptr::null_mut(),
            );

            // 定时关机区块
            let grp_txt = to_wide("定时关机");
            let grp = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                grp_txt.as_ptr(),
                WS_CHILD | WS_VISIBLE | BS_GROUPBOX,
                scale(20),
                scale(162),
                scale(380),
                scale(154),
                hwnd,
                ID_GRP_SCHED as HMENU,
                ptr::null_mut(),
                ptr::null_mut(),
            );

            let r_cd_txt = to_wide("倒计时：");
            let r_cd = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                r_cd_txt.as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | WS_GROUP | BS_AUTORADIOBUTTON,
                scale(34),
                scale(188),
                scale(88),
                scale(24),
                hwnd,
                ID_RADIO_COUNTDOWN as HMENU,
                ptr::null_mut(),
                ptr::null_mut(),
            );
            RADIO_CD_HWND.store(r_cd as isize, Ordering::SeqCst);

            let r_at_txt = to_wide("定时于：");
            let r_at = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                r_at_txt.as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_AUTORADIOBUTTON,
                scale(34),
                scale(220),
                scale(88),
                scale(24),
                hwnd,
                ID_RADIO_AT_TIME as HMENU,
                ptr::null_mut(),
                ptr::null_mut(),
            );
            RADIO_AT_HWND.store(r_at as isize, Ordering::SeqCst);

            let one_txt = to_wide("1");
            let e_cd_h = CreateWindowExW(
                WS_EX_CLIENTEDGE,
                edit_cls.as_ptr(),
                one_txt.as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | WS_GROUP | ES_CENTER | ES_NUMBER,
                scale(124),
                scale(188),
                scale(48),
                scale(24),
                hwnd,
                ID_EDIT_CD_HOUR as HMENU,
                ptr::null_mut(),
                ptr::null_mut(),
            );
            SendMessageW(e_cd_h, EM_SETLIMITTEXT, 3, 0);
            EDIT_CD_HOUR_HWND.store(e_cd_h as isize, Ordering::SeqCst);

            let h_lbl_txt = to_wide("小时");
            let l_cd_h = CreateWindowExW(
                0,
                lbl_cls.as_ptr(),
                h_lbl_txt.as_ptr(),
                WS_CHILD | WS_VISIBLE | SS_LEFT,
                scale(176),
                scale(191),
                scale(36),
                scale(20),
                hwnd,
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
            );

            let zero_txt = to_wide("0");
            let e_cd_m = CreateWindowExW(
                WS_EX_CLIENTEDGE,
                edit_cls.as_ptr(),
                zero_txt.as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | ES_CENTER | ES_NUMBER,
                scale(216),
                scale(188),
                scale(48),
                scale(24),
                hwnd,
                ID_EDIT_CD_MIN as HMENU,
                ptr::null_mut(),
                ptr::null_mut(),
            );
            SendMessageW(e_cd_m, EM_SETLIMITTEXT, 4, 0);
            EDIT_CD_MIN_HWND.store(e_cd_m as isize, Ordering::SeqCst);

            let m_lbl_txt = to_wide("分钟");
            let l_cd_m = CreateWindowExW(
                0,
                lbl_cls.as_ptr(),
                m_lbl_txt.as_ptr(),
                WS_CHILD | WS_VISIBLE | SS_LEFT,
                scale(268),
                scale(191),
                scale(40),
                scale(20),
                hwnd,
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
            );

            // 预填当前时间 + 1 小时
            let def_st = ft_to_st(now_local_ft() + 3600 * TICKS_PER_SEC)
                .unwrap_or_else(|| now_local_st());
            let def_h = to_wide(&format!("{:02}", def_st.w_hour));
            let def_m = to_wide(&format!("{:02}", def_st.w_minute));

            let e_at_h = CreateWindowExW(
                WS_EX_CLIENTEDGE,
                edit_cls.as_ptr(),
                def_h.as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | ES_CENTER | ES_NUMBER,
                scale(124),
                scale(220),
                scale(48),
                scale(24),
                hwnd,
                ID_EDIT_AT_HOUR as HMENU,
                ptr::null_mut(),
                ptr::null_mut(),
            );
            SendMessageW(e_at_h, EM_SETLIMITTEXT, 2, 0);
            EDIT_AT_HOUR_HWND.store(e_at_h as isize, Ordering::SeqCst);

            let colon_txt = to_wide(":");
            let l_colon = CreateWindowExW(
                0,
                lbl_cls.as_ptr(),
                colon_txt.as_ptr(),
                WS_CHILD | WS_VISIBLE | SS_CENTER,
                scale(174),
                scale(223),
                scale(16),
                scale(20),
                hwnd,
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
            );

            let e_at_m = CreateWindowExW(
                WS_EX_CLIENTEDGE,
                edit_cls.as_ptr(),
                def_m.as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | ES_CENTER | ES_NUMBER,
                scale(192),
                scale(220),
                scale(48),
                scale(24),
                hwnd,
                ID_EDIT_AT_MIN as HMENU,
                ptr::null_mut(),
                ptr::null_mut(),
            );
            SendMessageW(e_at_m, EM_SETLIMITTEXT, 2, 0);
            EDIT_AT_MIN_HWND.store(e_at_m as isize, Ordering::SeqCst);

            let hint_txt = to_wide("（过时顺延明天）");
            let l_hint = CreateWindowExW(
                0,
                lbl_cls.as_ptr(),
                hint_txt.as_ptr(),
                WS_CHILD | WS_VISIBLE | SS_LEFT,
                scale(246),
                scale(223),
                scale(146),
                scale(20),
                hwnd,
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
            );

            let b_start_txt = to_wide("启动定时");
            let b_start = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                b_start_txt.as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_PUSHBUTTON,
                scale(34),
                scale(252),
                scale(96),
                scale(28),
                hwnd,
                ID_BTN_SCHED_START as HMENU,
                ptr::null_mut(),
                ptr::null_mut(),
            );
            BTN_SCHED_START_HWND.store(b_start as isize, Ordering::SeqCst);

            let b_cancel_txt = to_wide("取消定时");
            let b_cancel = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                b_cancel_txt.as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_PUSHBUTTON,
                scale(138),
                scale(252),
                scale(96),
                scale(28),
                hwnd,
                ID_BTN_SCHED_CANCEL as HMENU,
                ptr::null_mut(),
                ptr::null_mut(),
            );
            BTN_SCHED_CANCEL_HWND.store(b_cancel as isize, Ordering::SeqCst);

            let sched_init = to_wide("未设置定时关机");
            let l_sched = CreateWindowExW(
                0,
                lbl_cls.as_ptr(),
                sched_init.as_ptr(),
                WS_CHILD | WS_VISIBLE | SS_LEFT,
                scale(34),
                scale(286),
                scale(356),
                scale(20),
                hwnd,
                ID_LBL_SCHED_STATUS as HMENU,
                ptr::null_mut(),
                ptr::null_mut(),
            );
            LBL_SCHED_STATUS_HWND.store(l_sched as isize, Ordering::SeqCst);

            let empty = to_wide("");
            let lbl_status = CreateWindowExW(
                0,
                lbl_cls.as_ptr(),
                empty.as_ptr(),
                WS_CHILD | WS_VISIBLE | SS_LEFT,
                scale(22),
                scale(328),
                scale(376),
                scale(116),
                hwnd,
                ID_LBL_STATUS as HMENU,
                ptr::null_mut(),
                ptr::null_mut(),
            );
            STATUS_LABEL.store(lbl_status as isize, Ordering::SeqCst);

            if !font.is_null() {
                for ctrl in [
                    chk_sleep,
                    chk_shut,
                    chk_mute,
                    btn_off,
                    grp,
                    r_cd,
                    r_at,
                    e_cd_h,
                    l_cd_h,
                    e_cd_m,
                    l_cd_m,
                    e_at_h,
                    l_colon,
                    e_at_m,
                    l_hint,
                    b_start,
                    b_cancel,
                    l_sched,
                    lbl_status,
                ] {
                    SendMessageW(ctrl, WM_SETFONT, font as WPARAM, 1);
                }
            }

            // 监听显示器开关状态以校验背光熄灭并自动恢复声音
            let pwr_h = RegisterPowerSettingNotification(
                hwnd,
                &GUID_CONSOLE_DISPLAY_STATE,
                DEVICE_NOTIFY_WINDOW_HANDLE,
            );
            POWER_NOTIFY_HANDLE.store(pwr_h as isize, Ordering::SeqCst);

            // 启动默认全勾选并立即生效
            add_tray_icon(hwnd);
            set_checkbox_ui(chk_mute, true);
            sync_sched_controls();
            apply_sleep_state(hwnd, true);
            apply_shutdown_state(hwnd, true);
            0
        }

        WM_CTLCOLORSTATIC => {
            let hdc = w_param as HDC;
            SetBkMode(hdc, TRANSPARENT);
            SetBkColor(hdc, GetSysColor(COLOR_BTNFACE));
            GetSysColorBrush(COLOR_BTNFACE) as LRESULT
        }

        WM_SYSCOMMAND => {
            if (w_param & 0xFFF0) == SC_MINIMIZE {
                hide_to_tray(hwnd);
                return 0;
            }
            DefWindowProcW(hwnd, msg, w_param, l_param)
        }

        WM_SIZE => {
            if w_param == SIZE_MINIMIZED {
                hide_to_tray(hwnd);
                return 0;
            }
            DefWindowProcW(hwnd, msg, w_param, l_param)
        }

        WM_COMMAND => {
            let ctrl_id = (w_param & 0xFFFF) as isize;
            let notif = ((w_param >> 16) & 0xFFFF) as u16;
            if notif != BN_CLICKED {
                return 0;
            }

            match ctrl_id {
                ID_CHK_SLEEP => {
                    let chk_hwnd = l_param as HWND;
                    let checked = SendMessageW(chk_hwnd, BM_GETCHECK, 0, 0) as WPARAM == BST_CHECKED;
                    apply_sleep_state(hwnd, checked);
                }
                ID_CHK_SHUTDOWN => {
                    let chk_hwnd = l_param as HWND;
                    let checked = SendMessageW(chk_hwnd, BM_GETCHECK, 0, 0) as WPARAM == BST_CHECKED;
                    apply_shutdown_state(hwnd, checked);
                }
                ID_CHK_MUTE_OFF => {
                    let chk_hwnd = l_param as HWND;
                    let checked = SendMessageW(chk_hwnd, BM_GETCHECK, 0, 0) as WPARAM == BST_CHECKED;
                    MUTE_ON_SCREEN_OFF.store(checked, Ordering::SeqCst);
                    if !checked {
                        restore_mute_if_needed(
                            hwnd,
                            "已关闭关屏静音，自动恢复声音",
                            UnmuteMode::FinalBestEffort,
                        );
                    }
                    refresh_status_label();
                }
                ID_BTN_SCREEN_OFF => trigger_screen_off(hwnd),
                ID_RADIO_COUNTDOWN => {
                    SCHED_MODE.store(0, Ordering::SeqCst);
                    sync_sched_controls();
                }
                ID_RADIO_AT_TIME => {
                    SCHED_MODE.store(1, Ordering::SeqCst);
                    sync_sched_controls();
                }
                ID_BTN_SCHED_START => start_scheduled_shutdown(hwnd),
                ID_BTN_SCHED_CANCEL => cancel_scheduled_shutdown(hwnd, "已取消定时关机"),
                _ => {}
            }
            0
        }

        WM_TRAYICON => {
            let mouse_msg = l_param as u32;
            if mouse_msg == WM_LBUTTONUP {
                restore_from_tray(hwnd);
            } else if mouse_msg == WM_RBUTTONUP {
                show_tray_menu(hwnd);
            }
            0
        }

        WM_TIMER => {
            if w_param == TIMER_SCREEN_OFF {
                on_screen_off_timer(hwnd);
            } else if w_param == TIMER_SCREEN_OFF_VERIFY {
                on_screen_off_verify_timer(hwnd);
            } else if w_param == TIMER_SHUTDOWN_TICK {
                on_shutdown_timer_tick(hwnd);
            } else if w_param == TIMER_UNMUTE_RETRY {
                let reason = get_pending_unmute_reason();
                restore_mute_if_needed(hwnd, &reason, UnmuteMode::AutoRetry);
            }
            0
        }

        WM_POWERBROADCAST => {
            if w_param == PBT_POWERSETTINGCHANGE && l_param != 0 {
                let base = l_param as *const u8;
                let guid = ptr::read_unaligned(base as *const GUID);
                if guid == GUID_CONSOLE_DISPLAY_STATE {
                    let data_len = ptr::read_unaligned(base.add(16) as *const u32);
                    let state = if data_len >= 4 {
                        ptr::read_unaligned(base.add(20) as *const u32)
                    } else if data_len >= 1 {
                        *base.add(20) as u32
                    } else {
                        return 1;
                    };

                    if state == 0 {
                        // 系统确认显示器已断电（背光已熄灭）
                        KillTimer(hwnd, TIMER_SCREEN_OFF_VERIFY);
                        SCREEN_SAW_OFF.store(true, Ordering::SeqCst);
                        if SCREEN_OFF_VERIFY_STAGE.swap(0, Ordering::SeqCst) != 0 {
                            set_last_event(format!("{} 屏幕已彻底关闭（背光已熄灭）", now_hms()));
                            refresh_status_label();
                        }
                    } else if state == 1 {
                        KillTimer(hwnd, TIMER_SCREEN_OFF_VERIFY);
                        SCREEN_OFF_VERIFY_STAGE.store(0, Ordering::SeqCst);
                        restore_display_timeout();

                        if MUTED_BY_APP.load(Ordering::SeqCst) {
                            let elapsed = GetTickCount64()
                                .saturating_sub(SCREEN_OFF_TRIGGER_TICK.load(Ordering::SeqCst));
                            if SCREEN_SAW_OFF.swap(false, Ordering::SeqCst) || elapsed >= 2000 {
                                UNMUTE_RETRY_COUNT.store(0, Ordering::SeqCst);
                                restore_mute_if_needed(
                                    hwnd,
                                    "屏幕已点亮，自动恢复声音",
                                    UnmuteMode::AutoRetry,
                                );
                            }
                        } else {
                            SCREEN_SAW_OFF.store(false, Ordering::SeqCst);
                        }
                    }
                }
            } else if w_param == PBT_APMRESUMEAUTOMATIC || w_param == PBT_APMRESUMESUSPEND {
                if PREVENT_SLEEP.load(Ordering::SeqCst) {
                    SetThreadExecutionState(ES_CONTINUOUS | ES_SYSTEM_REQUIRED);
                    set_system_power_request(true);
                }
                if UNMUTE_PENDING.load(Ordering::SeqCst) {
                    UNMUTE_RETRY_COUNT.store(0, Ordering::SeqCst);
                    restore_mute_if_needed(hwnd, "唤醒后自动恢复声音", UnmuteMode::AutoRetry);
                }
            }
            1
        }

        WM_QUERYENDSESSION => {
            if ALLOW_SELF_SHUTDOWN.load(Ordering::SeqCst) {
                1
            } else if PREVENT_SHUTDOWN.load(Ordering::SeqCst) {
                set_last_event(format!("{} 已拦截一次关机/重启请求", now_hms()));
                refresh_status_label();
                0
            } else {
                DefWindowProcW(hwnd, msg, w_param, l_param)
            }
        }

        WM_ENDSESSION => {
            if w_param != 0 {
                cleanup(hwnd);
            }
            0
        }

        WM_DESTROY => {
            cleanup(hwnd);
            let font = FONT_HANDLE.swap(0, Ordering::SeqCst);
            if font != 0 {
                DeleteObject(font as *mut c_void);
            }
            PostQuitMessage(0);
            0
        }

        _ => {
            let tb_msg = TASKBAR_CREATED_MSG.load(Ordering::SeqCst);
            if tb_msg != 0 && msg == tb_msg {
                add_tray_icon(hwnd);
                return 0;
            }
            let show_msg = SHOW_EXISTING_MSG.load(Ordering::SeqCst);
            if show_msg != 0 && msg == show_msg {
                restore_from_tray(hwnd);
                return 0;
            }
            DefWindowProcW(hwnd, msg, w_param, l_param)
        }
    }
}

fn main() {
    unsafe {
        // 防多开：若已有实例，唤出已有窗口并退出
        let mutex_name = to_wide(SINGLE_INSTANCE_MUTEX);
        let show_msg_name = to_wide(SHOW_EXISTING_MSG_NAME);
        let show_msg = RegisterWindowMessageW(show_msg_name.as_ptr());
        SHOW_EXISTING_MSG.store(show_msg, Ordering::SeqCst);

        let mutex = CreateMutexW(ptr::null_mut(), 0, mutex_name.as_ptr());
        if !mutex.is_null() && GetLastError() == ERROR_ALREADY_EXISTS {
            let class_name = to_wide(CLASS_NAME);
            let mut existing: HWND = ptr::null_mut();
            for _ in 0..5 {
                existing = FindWindowW(class_name.as_ptr(), ptr::null());
                if !existing.is_null() {
                    break;
                }
                Sleep(100);
            }
            if !existing.is_null() {
                let mut pid = 0u32;
                GetWindowThreadProcessId(existing, &mut pid);
                if pid != 0 {
                    AllowSetForegroundWindow(pid);
                } else {
                    AllowSetForegroundWindow(ASFW_ANY);
                }
                if show_msg != 0 {
                    PostMessageW(existing, show_msg, 0, 0);
                } else {
                    ShowWindow(existing, SW_RESTORE);
                    SetForegroundWindow(existing);
                }
            }
            CloseHandle(mutex);
            return;
        }

        let com_hr = CoInitializeEx(ptr::null_mut(), COINIT_APARTMENTTHREADED);
        let com_inited = com_hr == 0 || com_hr == 1;

        SetProcessDPIAware();
        let hdc = GetDC(ptr::null_mut());
        if !hdc.is_null() {
            let dpi = GetDeviceCaps(hdc, LOGPIXELSX);
            if dpi > 0 {
                DPI_VALUE.store(dpi, Ordering::SeqCst);
            }
            ReleaseDC(ptr::null_mut(), hdc);
        }

        let tb_name = to_wide("TaskbarCreated");
        TASKBAR_CREATED_MSG.store(RegisterWindowMessageW(tb_name.as_ptr()), Ordering::SeqCst);

        let h_instance = GetModuleHandleW(ptr::null());
        let mut big_icon = LoadImageW(
            h_instance,
            IDI_APP_ICON,
            IMAGE_ICON,
            GetSystemMetrics(SM_CXICON),
            GetSystemMetrics(SM_CYICON),
            LR_SHARED,
        ) as HICON;
        if big_icon.is_null() {
            big_icon = LoadIconW(ptr::null_mut(), IDI_APPLICATION);
        }

        let mut small_icon = LoadImageW(
            h_instance,
            IDI_APP_ICON,
            IMAGE_ICON,
            GetSystemMetrics(SM_CXSMICON),
            GetSystemMetrics(SM_CYSMICON),
            LR_SHARED,
        ) as HICON;
        if small_icon.is_null() {
            small_icon = big_icon;
        }
        TRAY_ICON.store(small_icon as isize, Ordering::SeqCst);

        let class_name = to_wide(CLASS_NAME);
        let title = to_wide("保持清醒");

        let wc = WNDCLASSW {
            style: 0,
            lpfn_wnd_proc: Some(wnd_proc),
            cb_cls_extra: 0,
            cb_wnd_extra: 0,
            h_instance,
            h_icon: big_icon,
            h_cursor: LoadCursorW(ptr::null_mut(), IDC_ARROW),
            hbr_background: (COLOR_BTNFACE + 1) as HBRUSH,
            lpsz_menu_name: ptr::null(),
            lpsz_class_name: class_name.as_ptr(),
        };

        if RegisterClassW(&wc) != 0 {
            let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;
            let mut rc = RECT {
                left: 0,
                top: 0,
                right: scale(420),
                bottom: scale(458),
            };
            AdjustWindowRectEx(&mut rc, style, 0, 0);
            let win_w = rc.right - rc.left;
            let win_h = rc.bottom - rc.top;
            let x = (GetSystemMetrics(SM_CXSCREEN) - win_w) / 2;
            let y = (GetSystemMetrics(SM_CYSCREEN) - win_h) / 2;

            let hwnd = CreateWindowExW(
                0,
                class_name.as_ptr(),
                title.as_ptr(),
                style,
                x,
                y,
                win_w,
                win_h,
                ptr::null_mut(),
                ptr::null_mut(),
                h_instance,
                ptr::null_mut(),
            );

            if !hwnd.is_null() {
                SendMessageW(hwnd, WM_SETICON, ICON_BIG, big_icon as LPARAM);
                SendMessageW(hwnd, WM_SETICON, ICON_SMALL, small_icon as LPARAM);

                ShowWindow(hwnd, SW_SHOW);
                UpdateWindow(hwnd);

                let mut msg = MSG {
                    hwnd: ptr::null_mut(),
                    message: 0,
                    w_param: 0,
                    l_param: 0,
                    time: 0,
                    pt: POINT { x: 0, y: 0 },
                };

                while GetMessageW(&mut msg, ptr::null_mut(), 0, 0) > 0 {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            }
        }

        if com_inited {
            CoUninitialize();
        }
        if !mutex.is_null() {
            CloseHandle(mutex);
        }
    }
}
