use std::mem;
use std::ptr;
use std::sync::atomic::Ordering;

use crate::audio::{restore_mute_if_needed, UnmuteMode};
use crate::power::{
    apply_shutdown_state, apply_sleep_state, disarm_screen_guard, trigger_screen_off,
};
use crate::power_dlg::open_power_settings_window;
use crate::refresh_status_label;
use crate::schedule::{
    cancel_scheduled_shutdown, open_sched_settings_window, remaining_shutdown_secs,
};
use crate::state::*;
use crate::win32::*;

// 托盘与窗口操作
pub unsafe fn build_notify_data(hwnd: HWND) -> NOTIFYICONDATAW {
    let mut nid: NOTIFYICONDATAW = mem::zeroed();
    nid.cb_size = mem::size_of::<NOTIFYICONDATAW>() as u32;
    nid.h_wnd = hwnd;
    nid.u_id = TRAY_ICON_ID;
    nid
}


pub fn tray_tooltip_text() -> String {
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
    let idle = IDLE_SHUTDOWN_MINS.load(Ordering::SeqCst);
    let mut tip = format!("{} | 防休眠:{} 防关机:{}", APP_TITLE, s, g);
    if let Some(secs) = remaining_shutdown_secs() {
        tip.push_str(&format!(" | 定时:{}", format_duration(secs)));
    } else if idle > 0 {
        tip.push_str(&format!(" | 空闲关机:{}分", idle));
    }
    tip
}

pub unsafe fn add_tray_icon(hwnd: HWND) {
    let mut nid = build_notify_data(hwnd);
    nid.u_flags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
    nid.u_callback_message = WM_TRAYICON;
    nid.h_icon = TRAY_ICON.load(Ordering::SeqCst) as HICON;
    write_wide_fixed(&mut nid.sz_tip, &tray_tooltip_text());
    Shell_NotifyIconW(NIM_ADD, &nid);
}

pub unsafe fn update_tray_tooltip(hwnd: HWND) {
    let mut nid = build_notify_data(hwnd);
    nid.u_flags = NIF_TIP;
    write_wide_fixed(&mut nid.sz_tip, &tray_tooltip_text());
    Shell_NotifyIconW(NIM_MODIFY, &nid);
}

pub unsafe fn remove_tray_icon(hwnd: HWND) {
    let nid = build_notify_data(hwnd);
    Shell_NotifyIconW(NIM_DELETE, &nid);
}

pub unsafe fn hide_to_tray(hwnd: HWND) {
    ShowWindow(hwnd, SW_HIDE);
}

pub unsafe fn restore_from_tray(hwnd: HWND) {
    if IsIconic(hwnd) != 0 {
        ShowWindow(hwnd, SW_RESTORE);
    } else {
        ShowWindow(hwnd, SW_SHOW);
    }
    SetForegroundWindow(hwnd);
}


// 顶部菜单栏构建
pub unsafe fn build_main_menu_bar() -> HMENU {
    let bar = CreateMenu();
    if bar.is_null() {
        return ptr::null_mut();
    }

    let power_menu = CreatePopupMenu();
    if !power_menu.is_null() {
        let s_open = to_wide("息屏 / 睡眠 / 休眠 / 空闲关机设置...");
        let s_ref = to_wide("刷新当前系统电源配置");
        AppendMenuW(power_menu, MF_STRING, ID_BAR_OPEN_POWER, s_open.as_ptr());
        AppendMenuW(power_menu, MF_STRING, ID_BAR_REFRESH_POWER, s_ref.as_ptr());

        let title = to_wide("电源与休眠(&P)");
        AppendMenuW(bar, MF_POPUP, power_menu as usize, title.as_ptr());
    }

    let sched_menu = CreatePopupMenu();
    if !sched_menu.is_null() {
        let s_open = to_wide("打开定时关机设置...");
        let s_cancel = to_wide("取消当前定时关机");
        AppendMenuW(sched_menu, MF_STRING, ID_BAR_OPEN_SCHED, s_open.as_ptr());
        AppendMenuW(sched_menu, MF_STRING, ID_BAR_CANCEL_SCHED, s_cancel.as_ptr());

        let title = to_wide("定时关机(&T)");
        AppendMenuW(bar, MF_POPUP, sched_menu as usize, title.as_ptr());
    }

    let win_menu = CreatePopupMenu();
    if !win_menu.is_null() {
        let s_hide = to_wide("最小化到托盘");
        let s_exit = to_wide("退出并解除防休眠");
        AppendMenuW(win_menu, MF_STRING, ID_BAR_HIDE_TRAY, s_hide.as_ptr());
        AppendMenuW(win_menu, MF_SEPARATOR, 0, ptr::null());
        AppendMenuW(win_menu, MF_STRING, ID_BAR_EXIT, s_exit.as_ptr());

        let title = to_wide("窗口(&W)");
        AppendMenuW(bar, MF_POPUP, win_menu as usize, title.as_ptr());
    }

    bar
}

// 托盘扁平右键菜单
pub unsafe fn show_tray_menu(hwnd: HWND) {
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
    let guard_flags = MF_STRING
        | if GUARD_BLACK_GLOW.load(Ordering::SeqCst) {
            MF_CHECKED
        } else {
            0
        };

    let s_show = to_wide("显示主窗口");
    let s_sleep = to_wide("禁止休眠 / 睡眠");
    let s_shut = to_wide("禁止关机 / 重启");
    let s_mute = to_wide("关闭屏幕时自动静音");
    let s_guard = to_wide("防发黑光 / 误亮自动补关");
    let s_off = to_wide("立即关闭屏幕");
    let s_power = to_wide("电源与休眠时间设置...");
    let s_sched = to_wide("定时关机设置...");
    let s_exit = to_wide("退出并解除防休眠");

    AppendMenuW(menu, MF_STRING, ID_MENU_SHOW, s_show.as_ptr());
    AppendMenuW(menu, MF_SEPARATOR, 0, ptr::null());
    AppendMenuW(menu, sleep_flags, ID_MENU_TOGGLE_SLEEP, s_sleep.as_ptr());
    AppendMenuW(menu, shut_flags, ID_MENU_TOGGLE_SHUTDOWN, s_shut.as_ptr());
    AppendMenuW(menu, mute_flags, ID_MENU_TOGGLE_MUTE_OFF, s_mute.as_ptr());
    AppendMenuW(menu, guard_flags, ID_MENU_TOGGLE_GUARD, s_guard.as_ptr());
    AppendMenuW(menu, MF_STRING, ID_MENU_SCREEN_OFF, s_off.as_ptr());
    AppendMenuW(menu, MF_SEPARATOR, 0, ptr::null());
    AppendMenuW(menu, MF_STRING, ID_MENU_OPEN_POWER, s_power.as_ptr());
    AppendMenuW(menu, MF_STRING, ID_MENU_OPEN_SCHED, s_sched.as_ptr());

    if let Some(secs) = remaining_shutdown_secs() {
        let s_cancel = to_wide(&format!("取消定时关机（剩余 {}）", format_duration(secs)));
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
            apply_sleep_state(hwnd, next, true);
        }
        ID_MENU_TOGGLE_SHUTDOWN => {
            let next = !PREVENT_SHUTDOWN.load(Ordering::SeqCst);
            apply_shutdown_state(hwnd, next, true);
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
        ID_MENU_TOGGLE_GUARD => {
            let next = !GUARD_BLACK_GLOW.load(Ordering::SeqCst);
            GUARD_BLACK_GLOW.store(next, Ordering::SeqCst);
            set_checkbox_ui(CHK_GUARD_HWND.load(Ordering::SeqCst) as HWND, next);
            if !next {
                disarm_screen_guard(hwnd);
            }
            refresh_status_label();
        }
        ID_MENU_SCREEN_OFF => trigger_screen_off(hwnd),
        ID_MENU_OPEN_POWER => open_power_settings_window(hwnd),
        ID_MENU_OPEN_SCHED => open_sched_settings_window(hwnd),
        ID_MENU_CANCEL_SCHED => cancel_scheduled_shutdown(hwnd, "已从托盘取消定时关机"),
        ID_MENU_EXIT => {
            DestroyWindow(hwnd);
        }
        _ => {}
    }
}

