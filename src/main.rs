#![windows_subsystem = "windows"]

use std::ffi::c_void;
use std::mem;
use std::ptr;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicIsize, AtomicU32, AtomicU8, Ordering};
use std::sync::Mutex;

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

// 电源控制标志
const ES_SYSTEM_REQUIRED: u32 = 0x0000_0001;
const ES_CONTINUOUS: u32 = 0x8000_0000;

// 窗口与控件样式
const WS_OVERLAPPED: u32 = 0x0000_0000;
const WS_CAPTION: u32 = 0x00C0_0000;
const WS_SYSMENU: u32 = 0x0008_0000;
const WS_MINIMIZEBOX: u32 = 0x0002_0000;
const WS_CHILD: u32 = 0x4000_0000;
const WS_VISIBLE: u32 = 0x1000_0000;
const WS_TABSTOP: u32 = 0x0001_0000;
const BS_PUSHBUTTON: u32 = 0x0000_0000;
const BS_AUTOCHECKBOX: u32 = 0x0000_0003;
const SS_LEFT: u32 = 0x0000_0000;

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
const PBT_APMRESUMESUSPEND: WPARAM = 0x0007;
const PBT_APMRESUMEAUTOMATIC: WPARAM = 0x0012;

const BM_GETCHECK: u32 = 0x00F0;
const BM_SETCHECK: u32 = 0x00F1;
const BST_UNCHECKED: WPARAM = 0;
const BST_CHECKED: WPARAM = 1;
const BN_CLICKED: u16 = 0;

// 图标与系统参数
const ICON_SMALL: WPARAM = 0;
const ICON_BIG: WPARAM = 1;
const IMAGE_ICON: u32 = 1;
const LR_SHARED: u32 = 0x0000_8000;
const SW_HIDE: i32 = 0;
const SW_SHOW: i32 = 5;
const SW_RESTORE: i32 = 9;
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
const ID_BTN_SCREEN_OFF: isize = 1003;
const ID_BTN_REFRESH: isize = 1004;
const ID_LBL_STATUS: isize = 1005;
const TIMER_SCREEN_OFF: usize = 1;

// 托盘右键菜单 ID
const ID_MENU_SHOW: usize = 2001;
const ID_MENU_TOGGLE_SLEEP: usize = 2002;
const ID_MENU_TOGGLE_SHUTDOWN: usize = 2003;
const ID_MENU_SCREEN_OFF: usize = 2004;
const ID_MENU_REFRESH: usize = 2005;
const ID_MENU_EXIT: usize = 2006;

// 健康状态码
const STATE_OFF: u8 = 0;
const STATE_OK: u8 = 1;
const STATE_REPAIRED: u8 = 2;
const STATE_FAILED: u8 = 3;

const SHUTDOWN_REASON: &str = "后台任务正在运行，已启用禁止关机保护";

static PREVENT_SLEEP: AtomicBool = AtomicBool::new(false);
static PREVENT_SHUTDOWN: AtomicBool = AtomicBool::new(false);
static SLEEP_HEALTH: AtomicU8 = AtomicU8::new(STATE_OFF);
static SHUTDOWN_HEALTH: AtomicU8 = AtomicU8::new(STATE_OFF);

static CHK_SLEEP_HWND: AtomicIsize = AtomicIsize::new(0);
static CHK_SHUTDOWN_HWND: AtomicIsize = AtomicIsize::new(0);
static STATUS_LABEL: AtomicIsize = AtomicIsize::new(0);
static FONT_HANDLE: AtomicIsize = AtomicIsize::new(0);
static TRAY_ICON: AtomicIsize = AtomicIsize::new(0);
static TASKBAR_CREATED_MSG: AtomicU32 = AtomicU32::new(0);
static DPI_VALUE: AtomicI32 = AtomicI32::new(96);

static LAST_CHECK: Mutex<String> = Mutex::new(String::new());
static LAST_EVENT: Mutex<String> = Mutex::new(String::new());

#[link(name = "kernel32")]
extern "system" {
    fn SetThreadExecutionState(es_flags: u32) -> u32;
    fn GetModuleHandleW(lp_module_name: *const u16) -> HINSTANCE;
    fn GetLocalTime(lp_system_time: *mut SYSTEMTIME);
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
    fn ShutdownBlockReasonQuery(
        h_wnd: HWND,
        pwsz_buff: *mut u16,
        pcch_buff: *mut u32,
    ) -> i32;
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

fn now_hms() -> String {
    let mut st: SYSTEMTIME = unsafe { mem::zeroed() };
    unsafe {
        GetLocalTime(&mut st);
    }
    format!("{:02}:{:02}:{:02}", st.w_hour, st.w_minute, st.w_second)
}

fn set_last_check(text: String) {
    let mut guard = LAST_CHECK.lock().unwrap_or_else(|e| e.into_inner());
    *guard = text;
}

fn get_last_check() -> String {
    let guard = LAST_CHECK.lock().unwrap_or_else(|e| e.into_inner());
    if guard.is_empty() {
        "尚未检测".to_string()
    } else {
        guard.clone()
    }
}

fn set_last_event(text: String) {
    let mut guard = LAST_EVENT.lock().unwrap_or_else(|e| e.into_inner());
    *guard = text;
}

fn get_last_event() -> String {
    let guard = LAST_EVENT.lock().unwrap_or_else(|e| e.into_inner());
    if guard.is_empty() {
        "无失效记录".to_string()
    } else {
        guard.clone()
    }
}

fn health_text(code: u8) -> &'static str {
    match code {
        STATE_OK => "已开启（正常）",
        STATE_REPAIRED => "已开启（曾失效，已自动恢复）",
        STATE_FAILED => "异常（开启或恢复失败）",
        _ => "已关闭",
    }
}

fn refresh_status_label() {
    let lbl = STATUS_LABEL.load(Ordering::SeqCst) as HWND;
    if lbl.is_null() {
        return;
    }
    let text = format!(
        "检测时间：{}\r\n• 禁止休眠 / 睡眠：{}\r\n• 禁止关机 / 重启：{}\r\n最近记录：{}",
        get_last_check(),
        health_text(SLEEP_HEALTH.load(Ordering::SeqCst)),
        health_text(SHUTDOWN_HEALTH.load(Ordering::SeqCst)),
        get_last_event(),
    );
    let wide = to_wide(&text);
    unsafe {
        SetWindowTextW(lbl, wide.as_ptr());
    }
}

unsafe fn build_notify_data(hwnd: HWND) -> NOTIFYICONDATAW {
    let mut nid: NOTIFYICONDATAW = mem::zeroed();
    nid.cb_size = mem::size_of::<NOTIFYICONDATAW>() as u32;
    nid.h_wnd = hwnd;
    nid.u_id = TRAY_ICON_ID;
    nid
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
    format!("保持清醒 | 防休眠:{} 防关机:{}", s, g)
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

unsafe fn apply_sleep_state(hwnd: HWND, enable: bool) -> bool {
    let flags = if enable {
        ES_CONTINUOUS | ES_SYSTEM_REQUIRED
    } else {
        ES_CONTINUOUS
    };
    let res = SetThreadExecutionState(flags);
    if res == 0 {
        SLEEP_HEALTH.store(STATE_FAILED, Ordering::SeqCst);
        set_last_event(format!("{} 调用防休眠 API 失败", now_hms()));
        set_checkbox_ui(
            CHK_SLEEP_HWND.load(Ordering::SeqCst) as HWND,
            PREVENT_SLEEP.load(Ordering::SeqCst),
        );
        refresh_status_label();
        return false;
    }

    PREVENT_SLEEP.store(enable, Ordering::SeqCst);
    SLEEP_HEALTH.store(if enable { STATE_OK } else { STATE_OFF }, Ordering::SeqCst);
    set_checkbox_ui(CHK_SLEEP_HWND.load(Ordering::SeqCst) as HWND, enable);
    update_tray_tooltip(hwnd);
    refresh_status_label();
    true
}

unsafe fn apply_shutdown_state(hwnd: HWND, enable: bool) -> bool {
    if enable {
        let reason = to_wide(SHUTDOWN_REASON);
        if ShutdownBlockReasonCreate(hwnd, reason.as_ptr()) == 0 {
            SHUTDOWN_HEALTH.store(STATE_FAILED, Ordering::SeqCst);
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
    SHUTDOWN_HEALTH.store(if enable { STATE_OK } else { STATE_OFF }, Ordering::SeqCst);
    set_checkbox_ui(CHK_SHUTDOWN_HWND.load(Ordering::SeqCst) as HWND, enable);
    update_tray_tooltip(hwnd);
    refresh_status_label();
    true
}

unsafe fn check_and_repair(hwnd: HWND, source: &str) {
    let ts = now_hms();
    let mut notes: Vec<&str> = Vec::new();

    if PREVENT_SLEEP.load(Ordering::SeqCst) {
        let prev = SetThreadExecutionState(ES_CONTINUOUS | ES_SYSTEM_REQUIRED);
        if prev == 0 {
            SLEEP_HEALTH.store(STATE_FAILED, Ordering::SeqCst);
            notes.push("防休眠检测/恢复失败");
        } else if (prev & ES_SYSTEM_REQUIRED) != 0 {
            SLEEP_HEALTH.store(STATE_OK, Ordering::SeqCst);
        } else {
            SLEEP_HEALTH.store(STATE_REPAIRED, Ordering::SeqCst);
            notes.push("防休眠已失效，已自动恢复");
        }
    } else {
        SLEEP_HEALTH.store(STATE_OFF, Ordering::SeqCst);
    }

    if PREVENT_SHUTDOWN.load(Ordering::SeqCst) {
        let mut buf = [0u16; 256];
        let mut len = buf.len() as u32;
        let ok = ShutdownBlockReasonQuery(hwnd, buf.as_mut_ptr(), &mut len);
        if ok != 0 && len > 0 && buf[0] != 0 {
            SHUTDOWN_HEALTH.store(STATE_OK, Ordering::SeqCst);
        } else {
            let reason = to_wide(SHUTDOWN_REASON);
            if ShutdownBlockReasonCreate(hwnd, reason.as_ptr()) != 0 {
                SHUTDOWN_HEALTH.store(STATE_REPAIRED, Ordering::SeqCst);
                notes.push("防关机已失效，已自动恢复");
            } else {
                SHUTDOWN_HEALTH.store(STATE_FAILED, Ordering::SeqCst);
                notes.push("防关机检测/恢复失败");
            }
        }
    } else {
        SHUTDOWN_HEALTH.store(STATE_OFF, Ordering::SeqCst);
    }

    set_last_check(format!("{}（{}）", ts, source));
    if !notes.is_empty() {
        set_last_event(format!("{} {}", ts, notes.join("；")));
    }

    update_tray_tooltip(hwnd);
    refresh_status_label();
}

unsafe fn trigger_screen_off(hwnd: HWND) {
    set_last_check(format!("{}（准备关屏）", now_hms()));
    let lbl = STATUS_LABEL.load(Ordering::SeqCst) as HWND;
    if !lbl.is_null() {
        let msg = to_wide("正在关闭屏幕…\r\n移动鼠标或按任意键即可点亮屏幕。\r\n后台任务会继续保持运行。");
        SetWindowTextW(lbl, msg.as_ptr());
    }
    SetTimer(hwnd, TIMER_SCREEN_OFF, 500, ptr::null());
}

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

    let s_show = to_wide("显示主窗口");
    let s_sleep = to_wide("禁止休眠 / 睡眠");
    let s_shut = to_wide("禁止关机 / 重启");
    let s_off = to_wide("立即关闭屏幕");
    let s_refresh = to_wide("刷新 / 检测状态");
    let s_exit = to_wide("退出并恢复默认睡眠");

    AppendMenuW(menu, MF_STRING, ID_MENU_SHOW, s_show.as_ptr());
    AppendMenuW(menu, MF_SEPARATOR, 0, ptr::null());
    AppendMenuW(menu, sleep_flags, ID_MENU_TOGGLE_SLEEP, s_sleep.as_ptr());
    AppendMenuW(menu, shut_flags, ID_MENU_TOGGLE_SHUTDOWN, s_shut.as_ptr());
    AppendMenuW(menu, MF_STRING, ID_MENU_SCREEN_OFF, s_off.as_ptr());
    AppendMenuW(menu, MF_STRING, ID_MENU_REFRESH, s_refresh.as_ptr());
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
        ID_MENU_SCREEN_OFF => trigger_screen_off(hwnd),
        ID_MENU_REFRESH => check_and_repair(hwnd, "托盘检测"),
        ID_MENU_EXIT => {
            DestroyWindow(hwnd);
        }
        _ => {}
    }
}

unsafe fn cleanup(hwnd: HWND) {
    KillTimer(hwnd, TIMER_SCREEN_OFF);
    remove_tray_icon(hwnd);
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

            let chk_sleep_txt = to_wide("禁止休眠 / 睡眠（保持后台运行）");
            let chk_sleep = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                chk_sleep_txt.as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_AUTOCHECKBOX,
                scale(22),
                scale(20),
                scale(356),
                scale(28),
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
                scale(54),
                scale(356),
                scale(28),
                hwnd,
                ID_CHK_SHUTDOWN as HMENU,
                ptr::null_mut(),
                ptr::null_mut(),
            );
            CHK_SHUTDOWN_HWND.store(chk_shut as isize, Ordering::SeqCst);

            let btn_off_txt = to_wide("立即关闭屏幕");
            let btn_off = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                btn_off_txt.as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_PUSHBUTTON,
                scale(22),
                scale(96),
                scale(206),
                scale(40),
                hwnd,
                ID_BTN_SCREEN_OFF as HMENU,
                ptr::null_mut(),
                ptr::null_mut(),
            );

            let btn_refresh_txt = to_wide("刷新 / 检测状态");
            let btn_refresh = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                btn_refresh_txt.as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_PUSHBUTTON,
                scale(240),
                scale(96),
                scale(138),
                scale(40),
                hwnd,
                ID_BTN_REFRESH as HMENU,
                ptr::null_mut(),
                ptr::null_mut(),
            );

            let empty = to_wide("");
            let lbl_status = CreateWindowExW(
                0,
                lbl_cls.as_ptr(),
                empty.as_ptr(),
                WS_CHILD | WS_VISIBLE | SS_LEFT,
                scale(22),
                scale(152),
                scale(356),
                scale(110),
                hwnd,
                ID_LBL_STATUS as HMENU,
                ptr::null_mut(),
                ptr::null_mut(),
            );
            STATUS_LABEL.store(lbl_status as isize, Ordering::SeqCst);

            if !font.is_null() {
                for ctrl in [chk_sleep, chk_shut, btn_off, btn_refresh, lbl_status] {
                    SendMessageW(ctrl, WM_SETFONT, font as WPARAM, 1);
                }
            }

            // 启动默认勾选并生效
            add_tray_icon(hwnd);
            set_last_check(format!("{}（启动初始化）", now_hms()));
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
                ID_BTN_SCREEN_OFF => {
                    trigger_screen_off(hwnd);
                }
                ID_BTN_REFRESH => {
                    check_and_repair(hwnd, "手动检测");
                }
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
                KillTimer(hwnd, TIMER_SCREEN_OFF);
                PostMessageW(hwnd, WM_SYSCOMMAND, SC_MONITORPOWER, 2);
                refresh_status_label();
            }
            0
        }

        WM_POWERBROADCAST => {
            if w_param == PBT_APMRESUMEAUTOMATIC || w_param == PBT_APMRESUMESUSPEND {
                check_and_repair(hwnd, "唤醒自动检测");
            }
            1
        }

        WM_QUERYENDSESSION => {
            if PREVENT_SHUTDOWN.load(Ordering::SeqCst) {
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
            DefWindowProcW(hwnd, msg, w_param, l_param)
        }
    }
}

fn main() {
    unsafe {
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

        let class_name = to_wide("KeepAwakeGuiWindowClass");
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

        if RegisterClassW(&wc) == 0 {
            return;
        }

        let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;
        let mut rc = RECT {
            left: 0,
            top: 0,
            right: scale(400),
            bottom: scale(280),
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

        if hwnd.is_null() {
            return;
        }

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
