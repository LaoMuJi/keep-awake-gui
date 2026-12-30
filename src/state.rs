use std::sync::atomic::{
    AtomicBool, AtomicI32, AtomicIsize, AtomicU32, AtomicU64, AtomicU8, Ordering,
};
use std::sync::Mutex;

use crate::win32::{GUID, HWND};

#[derive(Clone, Copy)]
pub struct DisplayTimeoutBackup {
    pub scheme_guid: GUID,
    pub ac_seconds: u32,
    pub dc_seconds: u32,
}

#[derive(Clone, Copy, Default)]
pub struct SystemPowerTimeouts {
    pub loaded: bool,
    pub ac_display_secs: u32,
    pub dc_display_secs: u32,
    pub ac_sleep_secs: u32,
    pub dc_sleep_secs: u32,
    pub ac_hibernate_secs: u32,
    pub dc_hibernate_secs: u32,
}

// 实例、注册表与窗口标识
pub const APP_TITLE: &str = "电源管家";
pub const CLASS_NAME: &str = "PowerGuardMainWindowClass";
pub const POWER_DLG_CLASS_NAME: &str = "PowerGuardPowerSettingsClass";
pub const SCHED_DLG_CLASS_NAME: &str = "PowerGuardScheduleSettingsClass";
pub const SINGLE_INSTANCE_MUTEX: &str = "Local\\PowerGuard_SingleInstance_Mutex_7C4E9A2D";
pub const SHOW_EXISTING_MSG_NAME: &str = "PowerGuard_ShowExistingWindow";
pub const REG_SUBKEY: &str = "Software\\PowerGuard";
pub const REG_VAL_IDLE_SHUTDOWN_MINS: &str = "IdleShutdownMinutes";
pub const REG_VAL_BACKUP_AC_SECS: &str = "BackupVideoIdleAC";
pub const REG_VAL_BACKUP_DC_SECS: &str = "BackupVideoIdleDC";
pub const REG_VAL_BACKUP_SCHEME: &str = "BackupVideoIdleScheme";
pub const SHUTDOWN_REASON: &str = "后台任务正在运行，已启用禁止关机保护";
pub const POWER_REQUEST_REASON: &str = "电源管家正在保护后台任务运行";


// 主窗口控件 ID
pub const ID_CHK_SLEEP: isize = 1001;
pub const ID_CHK_SHUTDOWN: isize = 1002;
pub const ID_CHK_MUTE_OFF: isize = 1003;
pub const ID_BTN_SCREEN_OFF: isize = 1004;
pub const ID_BTN_OPEN_POWER: isize = 1005;
pub const ID_BTN_OPEN_SCHED: isize = 1006;
pub const ID_LBL_STATUS: isize = 1007;
pub const ID_CHK_GUARD_BLACK: isize = 1008;

// 主窗口顶部菜单栏 ID
pub const ID_BAR_OPEN_POWER: usize = 1501;
pub const ID_BAR_REFRESH_POWER: usize = 1502;
pub const ID_BAR_OPEN_SCHED: usize = 1503;
pub const ID_BAR_CANCEL_SCHED: usize = 1504;
pub const ID_BAR_HIDE_TRAY: usize = 1505;
pub const ID_BAR_EXIT: usize = 1506;

// 托盘右键扁平菜单 ID
pub const ID_MENU_SHOW: usize = 2001;
pub const ID_MENU_TOGGLE_SLEEP: usize = 2002;
pub const ID_MENU_TOGGLE_SHUTDOWN: usize = 2003;
pub const ID_MENU_TOGGLE_MUTE_OFF: usize = 2004;
pub const ID_MENU_SCREEN_OFF: usize = 2005;
pub const ID_MENU_OPEN_POWER: usize = 2006;
pub const ID_MENU_OPEN_SCHED: usize = 2007;
pub const ID_MENU_CANCEL_SCHED: usize = 2008;
pub const ID_MENU_EXIT: usize = 2009;
pub const ID_MENU_TOGGLE_GUARD: usize = 2010;

// 二级窗口 1：电源与休眠时间设置控件 ID
pub const ID_EDIT_AC_DISP: isize = 3001;
pub const ID_EDIT_DC_DISP: isize = 3002;
pub const ID_EDIT_AC_SLEEP: isize = 3003;
pub const ID_EDIT_DC_SLEEP: isize = 3004;
pub const ID_EDIT_AC_HIB: isize = 3005;
pub const ID_EDIT_DC_HIB: isize = 3006;
pub const ID_EDIT_IDLE_SHUT: isize = 3007;
pub const ID_LBL_POWER_CONFLICT: isize = 3008;
pub const ID_BTN_POWER_APPLY: isize = 3009;
pub const ID_BTN_POWER_REFRESH: isize = 3010;
pub const ID_BTN_POWER_CLOSE: isize = 3011;

// 二级窗口 2：定时关机设置控件 ID
pub const ID_GRP_SCHED: isize = 4001;
pub const ID_RADIO_COUNTDOWN: isize = 4002;
pub const ID_RADIO_AT_TIME: isize = 4003;
pub const ID_EDIT_CD_HOUR: isize = 4004;
pub const ID_EDIT_CD_MIN: isize = 4005;
pub const ID_EDIT_AT_HOUR: isize = 4006;
pub const ID_EDIT_AT_MIN: isize = 4007;
pub const ID_BTN_SCHED_START: isize = 4008;
pub const ID_BTN_SCHED_CANCEL: isize = 4009;
pub const ID_BTN_SCHED_CLOSE: isize = 4010;
pub const ID_LBL_SCHED_STATUS: isize = 4011;

// 定时器 ID（统一挂载在主窗口上）
pub const TIMER_SCREEN_OFF: usize = 1;
pub const TIMER_SHUTDOWN_TICK: usize = 2;
pub const TIMER_UNMUTE_RETRY: usize = 3;
pub const TIMER_SCREEN_OFF_VERIFY: usize = 4;
pub const TIMER_IDLE_CHECK: usize = 5;
pub const TIMER_SCREEN_GUARD: usize = 6;
pub const TIMER_GUARD_CYCLE_OFF: usize = 7;

// 全局运行状态
pub static PREVENT_SLEEP: AtomicBool = AtomicBool::new(false);
pub static PREVENT_SHUTDOWN: AtomicBool = AtomicBool::new(false);
pub static ALLOW_SELF_SHUTDOWN: AtomicBool = AtomicBool::new(false);
pub static MUTE_ON_SCREEN_OFF: AtomicBool = AtomicBool::new(true);
pub static MUTED_BY_APP: AtomicBool = AtomicBool::new(false);
pub static UNMUTE_PENDING: AtomicBool = AtomicBool::new(false);
pub static UNMUTE_RETRY_COUNT: AtomicU32 = AtomicU32::new(0);
pub static SCREEN_SAW_OFF: AtomicBool = AtomicBool::new(false);
pub static SCREEN_OFF_VERIFY_STAGE: AtomicU8 = AtomicU8::new(0); // 0=无, 1=等原生息屏, 2=等兜底关屏
pub static SCREEN_OFF_TRIGGER_TICK: AtomicU64 = AtomicU64::new(0);

// 防发黑光/误亮自动补关守卫状态
pub static GUARD_BLACK_GLOW: AtomicBool = AtomicBool::new(true);
pub static SCREEN_OFF_PENDING_GUARD: AtomicBool = AtomicBool::new(false);
pub static SCREEN_GUARD_ACTIVE: AtomicBool = AtomicBool::new(false);
pub static SCREEN_OFF_INPUT_TIME: AtomicU32 = AtomicU32::new(0);
pub static SCREEN_OFF_ACTIVE_TICK: AtomicU64 = AtomicU64::new(0);
pub static GUARD_LAST_CHECK_TICK: AtomicU64 = AtomicU64::new(0);
pub static GUARD_LAST_REOFF_TICK: AtomicU64 = AtomicU64::new(0);
pub static GUARD_REOFF_COUNT: AtomicU32 = AtomicU32::new(0);
pub static GUARD_ESC_STAGE: AtomicU8 = AtomicU8::new(0); // 0=SC_MONITORPOWER(2), 1=-1->2重置信号脉冲
pub static GUARD_AUDIO_SAW_OFF: AtomicBool = AtomicBool::new(false);
pub static INTERNAL_WAKE_UNTIL_TICK: AtomicU64 = AtomicU64::new(0);

pub static IDLE_SHUTDOWN_MINS: AtomicU32 = AtomicU32::new(0);
pub static IDLE_SHUTDOWN_BASELINE_TICK: AtomicU64 = AtomicU64::new(0);

pub static SCHED_MODE: AtomicU8 = AtomicU8::new(0); // 0 = 倒计时, 1 = 指定未来时间
pub static SHUTDOWN_TARGET_FT: AtomicU64 = AtomicU64::new(0);
pub static LAST_TOOLTIP_MIN: AtomicU64 = AtomicU64::new(u64::MAX);
pub static LAST_CD_HOUR: AtomicU32 = AtomicU32::new(1);
pub static LAST_CD_MIN: AtomicU32 = AtomicU32::new(0);
pub static LAST_AT_HOUR: AtomicI32 = AtomicI32::new(-1);
pub static LAST_AT_MIN: AtomicI32 = AtomicI32::new(-1);

// 窗口与控件句柄
pub static APP_INSTANCE: AtomicIsize = AtomicIsize::new(0);
pub static MAIN_HWND: AtomicIsize = AtomicIsize::new(0);
pub static POWER_DLG_HWND: AtomicIsize = AtomicIsize::new(0);
pub static SCHED_DLG_HWND: AtomicIsize = AtomicIsize::new(0);

pub static CHK_SLEEP_HWND: AtomicIsize = AtomicIsize::new(0);
pub static CHK_SHUTDOWN_HWND: AtomicIsize = AtomicIsize::new(0);
pub static CHK_MUTE_HWND: AtomicIsize = AtomicIsize::new(0);
pub static CHK_GUARD_HWND: AtomicIsize = AtomicIsize::new(0);
pub static STATUS_LABEL: AtomicIsize = AtomicIsize::new(0);

pub static EDIT_AC_DISP_HWND: AtomicIsize = AtomicIsize::new(0);
pub static EDIT_DC_DISP_HWND: AtomicIsize = AtomicIsize::new(0);
pub static EDIT_AC_SLEEP_HWND: AtomicIsize = AtomicIsize::new(0);
pub static EDIT_DC_SLEEP_HWND: AtomicIsize = AtomicIsize::new(0);
pub static EDIT_AC_HIB_HWND: AtomicIsize = AtomicIsize::new(0);
pub static EDIT_DC_HIB_HWND: AtomicIsize = AtomicIsize::new(0);
pub static EDIT_IDLE_SHUT_HWND: AtomicIsize = AtomicIsize::new(0);
pub static LBL_POWER_CONFLICT_HWND: AtomicIsize = AtomicIsize::new(0);

pub static RADIO_CD_HWND: AtomicIsize = AtomicIsize::new(0);
pub static RADIO_AT_HWND: AtomicIsize = AtomicIsize::new(0);
pub static EDIT_CD_HOUR_HWND: AtomicIsize = AtomicIsize::new(0);
pub static EDIT_CD_MIN_HWND: AtomicIsize = AtomicIsize::new(0);
pub static EDIT_AT_HOUR_HWND: AtomicIsize = AtomicIsize::new(0);
pub static EDIT_AT_MIN_HWND: AtomicIsize = AtomicIsize::new(0);
pub static BTN_SCHED_START_HWND: AtomicIsize = AtomicIsize::new(0);
pub static BTN_SCHED_CANCEL_HWND: AtomicIsize = AtomicIsize::new(0);
pub static LBL_SCHED_STATUS_HWND: AtomicIsize = AtomicIsize::new(0);

pub static FONT_HANDLE: AtomicIsize = AtomicIsize::new(0);
pub static APP_BIG_ICON: AtomicIsize = AtomicIsize::new(0);
pub static TRAY_ICON: AtomicIsize = AtomicIsize::new(0);
pub static POWER_NOTIFY_HANDLE: AtomicIsize = AtomicIsize::new(0);
pub static SYSTEM_POWER_REQ: AtomicIsize = AtomicIsize::new(0);
pub static TASKBAR_CREATED_MSG: AtomicU32 = AtomicU32::new(0);
pub static SHOW_EXISTING_MSG: AtomicU32 = AtomicU32::new(0);
pub static DPI_VALUE: AtomicI32 = AtomicI32::new(96);

pub static LAST_EVENT: Mutex<String> = Mutex::new(String::new());
pub static SCHED_TARGET_TEXT: Mutex<String> = Mutex::new(String::new());
pub static MUTED_DEVICE_ID: Mutex<Option<String>> = Mutex::new(None);
pub static GUARD_AUDIO_DEVICE_ID: Mutex<Option<String>> = Mutex::new(None);
pub static PENDING_UNMUTE_REASON: Mutex<String> = Mutex::new(String::new());
pub static DISPLAY_TIMEOUT_BACKUP: Mutex<Option<DisplayTimeoutBackup>> = Mutex::new(None);
pub static CACHED_POWER_TIMEOUTS: Mutex<SystemPowerTimeouts> = Mutex::new(SystemPowerTimeouts {
    loaded: false,
    ac_display_secs: 0,
    dc_display_secs: 0,
    ac_sleep_secs: 0,
    dc_sleep_secs: 0,
    ac_hibernate_secs: 0,
    dc_hibernate_secs: 0,
});


pub fn main_hwnd() -> HWND {
    MAIN_HWND.load(Ordering::SeqCst) as HWND
}


pub fn set_last_event(text: String) {
    let mut guard = LAST_EVENT.lock().unwrap_or_else(|e| e.into_inner());
    *guard = text;
}

pub fn get_last_event() -> String {
    let guard = LAST_EVENT.lock().unwrap_or_else(|e| e.into_inner());
    if guard.is_empty() {
        "无".to_string()
    } else {
        guard.clone()
    }
}

pub fn set_sched_target_text(text: String) {
    let mut guard = SCHED_TARGET_TEXT.lock().unwrap_or_else(|e| e.into_inner());
    *guard = text;
}

pub fn get_sched_target_text() -> String {
    let guard = SCHED_TARGET_TEXT.lock().unwrap_or_else(|e| e.into_inner());
    guard.clone()
}

pub fn set_muted_device_id(id: Option<String>) {
    let mut guard = MUTED_DEVICE_ID.lock().unwrap_or_else(|e| e.into_inner());
    *guard = id;
}

pub fn get_muted_device_id() -> Option<String> {
    let guard = MUTED_DEVICE_ID.lock().unwrap_or_else(|e| e.into_inner());
    guard.clone()
}

pub fn set_guard_audio_device_id(id: Option<String>) {
    let mut guard = GUARD_AUDIO_DEVICE_ID
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    *guard = id;
}

pub fn get_guard_audio_device_id() -> Option<String> {
    let guard = GUARD_AUDIO_DEVICE_ID
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    guard.clone()
}

pub fn set_pending_unmute_reason(reason: &str) {
    let mut guard = PENDING_UNMUTE_REASON
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    guard.clear();
    guard.push_str(reason);
}

pub fn get_pending_unmute_reason() -> String {
    let guard = PENDING_UNMUTE_REASON
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    if guard.is_empty() {
        "屏幕已点亮，自动恢复声音".to_string()
    } else {
        guard.clone()
    }
}

pub fn get_cached_power_timeouts() -> SystemPowerTimeouts {
    *CACHED_POWER_TIMEOUTS
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}

pub fn set_cached_power_timeouts(t: SystemPowerTimeouts) {
    let mut guard = CACHED_POWER_TIMEOUTS
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    *guard = t;
}

