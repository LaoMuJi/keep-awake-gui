#![windows_subsystem = "windows"]

mod audio;
mod power;
mod power_dlg;
mod schedule;
mod state;
mod tray;
mod win32;

use std::ffi::c_void;
use std::ptr;
use std::sync::atomic::Ordering;

use audio::{mute_status_text, restore_mute_if_needed, UnmuteMode};
use power::{
    apply_idle_shutdown_timer, apply_shutdown_state, apply_sleep_state, arm_screen_guard,
    disarm_screen_guard, guard_status_text, load_idle_shutdown_mins, on_guard_cycle_off_timer,
    on_idle_check_timer, on_screen_guard_timer, on_screen_off_timer, on_screen_off_verify_timer,
    recover_stuck_display_timeout, refresh_cached_power_timeouts, restore_display_timeout,
    set_system_power_request, trigger_screen_off, user_has_new_input,
};
use power_dlg::{open_power_settings_window, power_wnd_proc, update_power_dlg_notice};
use schedule::{
    cancel_scheduled_shutdown, on_shutdown_timer_tick, open_sched_settings_window,
    remaining_shutdown_secs, sched_wnd_proc,
};
use state::*;
use tray::{
    add_tray_icon, build_main_menu_bar, hide_to_tray, remove_tray_icon, restore_from_tray,
    show_tray_menu,
};
use win32::*;

pub fn refresh_status_label() {
    let lbl = STATUS_LABEL.load(Ordering::SeqCst) as HWND;
    if lbl.is_null() {
        return;
    }
    let prevent_sleep = PREVENT_SLEEP.load(Ordering::SeqCst);
    let prevent_shut = PREVENT_SHUTDOWN.load(Ordering::SeqCst);

    let sleep_txt = if prevent_sleep {
        "已开启（后台任务正常跑）"
    } else {
        "已关闭"
    };
    let shut_txt = if prevent_shut {
        "已开启（关机时会拦截并提示）"
    } else {
        "已关闭"
    };

    let t = get_cached_power_timeouts();
    let power_line = if t.loaded {
        let on_ac = unsafe { is_on_ac_power() };
        let (src, disp, slp, hib) = if on_ac {
            (
                "电源",
                t.ac_display_secs,
                t.ac_sleep_secs,
                t.ac_hibernate_secs,
            )
        } else {
            (
                "电池",
                t.dc_display_secs,
                t.dc_sleep_secs,
                t.dc_hibernate_secs,
            )
        };
        let conflict = if prevent_sleep && (slp > 0 || hib > 0) {
            " [防休眠暂停]"
        } else {
            ""
        };
        format!(
            "系统({})：息屏 {} / 睡眠 {} / 休眠 {}{}",
            src,
            format_timeout_secs(disp),
            format_timeout_secs(slp),
            format_timeout_secs(hib),
            conflict
        )
    } else {
        "系统电源时间：未能读取".to_string()
    };

    let idle_mins = IDLE_SHUTDOWN_MINS.load(Ordering::SeqCst);
    let idle_line = if idle_mins == 0 {
        "已关闭".to_string()
    } else if prevent_shut {
        format!("{} 分钟（受禁止关机暂停）", idle_mins)
    } else {
        format!("无操作 {} 分钟后自动关机", idle_mins)
    };

    let sched_line = match remaining_shutdown_secs() {
        Some(secs) => format!(
            "剩余 {}（{}）",
            format_duration(secs),
            get_sched_target_text()
        ),
        None => "未设置".to_string(),
    };

    let text = format!(
        "• 禁止休眠 / 睡眠：{}\r\n• 禁止关机 / 重启：{}\r\n• 关屏自动静音：{}\r\n• 防发黑光补关：{}\r\n• {}\r\n• 空闲自动关机：{}\r\n• 定时关机：{}\r\n最近记录：{}",
        sleep_txt,
        shut_txt,
        mute_status_text(),
        guard_status_text(),
        power_line,
        idle_line,
        sched_line,
        get_last_event(),
    );
    let wide = to_wide(&text);
    unsafe {
        SetWindowTextW(lbl, wide.as_ptr());
    }
}


unsafe fn cleanup(hwnd: HWND) {
    KillTimer(hwnd, TIMER_SCREEN_OFF);
    KillTimer(hwnd, TIMER_SCREEN_OFF_VERIFY);
    KillTimer(hwnd, TIMER_SHUTDOWN_TICK);
    KillTimer(hwnd, TIMER_UNMUTE_RETRY);
    KillTimer(hwnd, TIMER_IDLE_CHECK);
    disarm_screen_guard(hwnd);

    let p_dlg = POWER_DLG_HWND.load(Ordering::SeqCst) as HWND;
    if !p_dlg.is_null() && IsWindow(p_dlg) != 0 {
        DestroyWindow(p_dlg);
    }
    let s_dlg = SCHED_DLG_HWND.load(Ordering::SeqCst) as HWND;
    if !s_dlg.is_null() && IsWindow(s_dlg) != 0 {
        DestroyWindow(s_dlg);
    }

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
            MAIN_HWND.store(hwnd as isize, Ordering::SeqCst);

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
                scale(14),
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
                scale(44),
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
                scale(74),
                scale(376),
                scale(26),
                hwnd,
                ID_CHK_MUTE_OFF as HMENU,
                ptr::null_mut(),
                ptr::null_mut(),
            );
            CHK_MUTE_HWND.store(chk_mute as isize, Ordering::SeqCst);

            let chk_guard_txt = to_wide("防发黑光 / 误亮自动补关（无操作时自动重关）");
            let chk_guard = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                chk_guard_txt.as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_AUTOCHECKBOX,
                scale(22),
                scale(104),
                scale(376),
                scale(26),
                hwnd,
                ID_CHK_GUARD_BLACK as HMENU,
                ptr::null_mut(),
                ptr::null_mut(),
            );
            CHK_GUARD_HWND.store(chk_guard as isize, Ordering::SeqCst);

            let btn_off_txt = to_wide("立即关闭屏幕");
            let btn_off = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                btn_off_txt.as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_PUSHBUTTON,
                scale(20),
                scale(140),
                scale(380),
                scale(36),
                hwnd,
                ID_BTN_SCREEN_OFF as HMENU,
                ptr::null_mut(),
                ptr::null_mut(),
            );

            let btn_power_txt = to_wide("电源与休眠时间...");
            let btn_power = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                btn_power_txt.as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_PUSHBUTTON,
                scale(20),
                scale(186),
                scale(184),
                scale(34),
                hwnd,
                ID_BTN_OPEN_POWER as HMENU,
                ptr::null_mut(),
                ptr::null_mut(),
            );

            let btn_sched_txt = to_wide("定时关机...");
            let btn_sched = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                btn_sched_txt.as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_PUSHBUTTON,
                scale(216),
                scale(186),
                scale(184),
                scale(34),
                hwnd,
                ID_BTN_OPEN_SCHED as HMENU,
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
                scale(232),
                scale(376),
                scale(194),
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
                    chk_guard,
                    btn_off,
                    btn_power,
                    btn_sched,
                    lbl_status,
                ] {
                    SendMessageW(ctrl, WM_SETFONT, font as WPARAM, 1);
                }
            }

            let pwr_h = RegisterPowerSettingNotification(
                hwnd,
                &GUID_CONSOLE_DISPLAY_STATE,
                DEVICE_NOTIFY_WINDOW_HANDLE,
            );
            POWER_NOTIFY_HANDLE.store(pwr_h as isize, Ordering::SeqCst);

            // 启动时修复上次异常残留的 1 秒息屏超时，再读取系统电源配置
            recover_stuck_display_timeout();
            refresh_cached_power_timeouts();
            let saved_idle_mins = load_idle_shutdown_mins();
            apply_idle_shutdown_timer(hwnd, saved_idle_mins);

            // 启动默认全勾选守护并立即生效（启动时不弹冲突框，状态栏会直接提示）
            add_tray_icon(hwnd);
            set_checkbox_ui(chk_mute, true);
            set_checkbox_ui(chk_guard, true);
            apply_sleep_state(hwnd, true, false);
            apply_shutdown_state(hwnd, true, false);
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
            let cmd_id = w_param & 0xFFFF;
            let notif = ((w_param >> 16) & 0xFFFF) as u16;
            if notif != BN_CLICKED {
                return 0;
            }

            match cmd_id as isize {
                ID_CHK_SLEEP => {
                    let chk_hwnd = l_param as HWND;
                    let checked =
                        SendMessageW(chk_hwnd, BM_GETCHECK, 0, 0) as WPARAM == BST_CHECKED;
                    apply_sleep_state(hwnd, checked, true);
                }
                ID_CHK_SHUTDOWN => {
                    let chk_hwnd = l_param as HWND;
                    let checked =
                        SendMessageW(chk_hwnd, BM_GETCHECK, 0, 0) as WPARAM == BST_CHECKED;
                    apply_shutdown_state(hwnd, checked, true);
                }
                ID_CHK_MUTE_OFF => {
                    let chk_hwnd = l_param as HWND;
                    let checked =
                        SendMessageW(chk_hwnd, BM_GETCHECK, 0, 0) as WPARAM == BST_CHECKED;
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
                ID_CHK_GUARD_BLACK => {
                    let chk_hwnd = l_param as HWND;
                    let checked =
                        SendMessageW(chk_hwnd, BM_GETCHECK, 0, 0) as WPARAM == BST_CHECKED;
                    GUARD_BLACK_GLOW.store(checked, Ordering::SeqCst);
                    if !checked {
                        disarm_screen_guard(hwnd);
                    }
                    refresh_status_label();
                }
                ID_BTN_SCREEN_OFF => trigger_screen_off(hwnd),
                ID_BTN_OPEN_POWER => open_power_settings_window(hwnd),
                ID_BTN_OPEN_SCHED => open_sched_settings_window(hwnd),
                _ => match cmd_id {
                    ID_BAR_OPEN_POWER => open_power_settings_window(hwnd),
                    ID_BAR_REFRESH_POWER => {
                        refresh_cached_power_timeouts();
                        set_last_event(format!("{} 已刷新当前系统电源方案", now_hms()));
                        refresh_status_label();
                        update_power_dlg_notice(None);
                    }
                    ID_BAR_OPEN_SCHED => open_sched_settings_window(hwnd),
                    ID_BAR_CANCEL_SCHED => {
                        if SHUTDOWN_TARGET_FT.load(Ordering::SeqCst) != 0 {
                            cancel_scheduled_shutdown(hwnd, "已取消定时关机");
                        } else {
                            set_last_event(format!("{} 当前没有进行中的定时关机", now_hms()));
                            refresh_status_label();
                        }
                    }
                    ID_BAR_HIDE_TRAY => hide_to_tray(hwnd),
                    ID_BAR_EXIT => {
                        DestroyWindow(hwnd);
                    }
                    _ => {}
                },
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
            } else if w_param == TIMER_IDLE_CHECK {
                on_idle_check_timer(hwnd);
            } else if w_param == TIMER_SCREEN_GUARD {
                on_screen_guard_timer(hwnd);
            } else if w_param == TIMER_GUARD_CYCLE_OFF {
                on_guard_cycle_off_timer(hwnd);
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
                        KillTimer(hwnd, TIMER_SCREEN_OFF_VERIFY);
                        SCREEN_SAW_OFF.store(true, Ordering::SeqCst);
                        if SCREEN_OFF_VERIFY_STAGE.swap(0, Ordering::SeqCst) != 0 {
                            set_last_event(format!("{} 屏幕已彻底关闭（背光已熄灭）", now_hms()));
                        }
                        if SCREEN_OFF_PENDING_GUARD.load(Ordering::SeqCst)
                            && !SCREEN_GUARD_ACTIVE.load(Ordering::SeqCst)
                        {
                            arm_screen_guard(hwnd);
                        } else {
                            refresh_status_label();
                        }
                    } else if state == 1 {
                        if GetTickCount64() < INTERNAL_WAKE_UNTIL_TICK.load(Ordering::SeqCst) {
                            return 1;
                        }
                        if SCREEN_GUARD_ACTIVE.load(Ordering::SeqCst) && !user_has_new_input() {
                            // 无键鼠操作的误亮：保持守卫与静音，触发尽快重新检测并补关
                            GUARD_LAST_CHECK_TICK.store(0, Ordering::SeqCst);
                            return 1;
                        }
                        KillTimer(hwnd, TIMER_SCREEN_OFF_VERIFY);
                        SCREEN_OFF_VERIFY_STAGE.store(0, Ordering::SeqCst);
                        disarm_screen_guard(hwnd);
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
                        refresh_status_label();
                    }
                }
            } else if w_param == PBT_APMRESUMEAUTOMATIC || w_param == PBT_APMRESUMESUSPEND {
                // 唤醒后重置空闲自动关机基线，防止因睡眠前长时间无操作导致唤醒瞬间误关机
                IDLE_SHUTDOWN_BASELINE_TICK.store(GetTickCount64(), Ordering::SeqCst);
                if PREVENT_SLEEP.load(Ordering::SeqCst) {
                    SetThreadExecutionState(ES_CONTINUOUS | ES_SYSTEM_REQUIRED);
                    set_system_power_request(true);
                }
                if UNMUTE_PENDING.load(Ordering::SeqCst) {
                    UNMUTE_RETRY_COUNT.store(0, Ordering::SeqCst);
                    restore_mute_if_needed(hwnd, "唤醒后自动恢复声音", UnmuteMode::AutoRetry);
                }
                refresh_cached_power_timeouts();
                refresh_status_label();
            } else if w_param == PBT_APMPOWERSTATUSCHANGE {
                refresh_cached_power_timeouts();
                refresh_status_label();
                update_power_dlg_notice(None);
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
            MAIN_HWND.store(0, Ordering::SeqCst);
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
        APP_INSTANCE.store(h_instance as isize, Ordering::SeqCst);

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
        APP_BIG_ICON.store(big_icon as isize, Ordering::SeqCst);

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

        let cursor = LoadCursorW(ptr::null_mut(), IDC_ARROW);
        let bg_brush = (COLOR_BTNFACE + 1) as HBRUSH;

        let class_name = to_wide(CLASS_NAME);
        let power_class_name = to_wide(POWER_DLG_CLASS_NAME);
        let sched_class_name = to_wide(SCHED_DLG_CLASS_NAME);
        let title = to_wide(APP_TITLE);

        let wc_main = WNDCLASSW {
            style: 0,
            lpfn_wnd_proc: Some(wnd_proc),
            cb_cls_extra: 0,
            cb_wnd_extra: 0,
            h_instance,
            h_icon: big_icon,
            h_cursor: cursor,
            hbr_background: bg_brush,
            lpsz_menu_name: ptr::null(),
            lpsz_class_name: class_name.as_ptr(),
        };

        let wc_power = WNDCLASSW {
            style: 0,
            lpfn_wnd_proc: Some(power_wnd_proc),
            cb_cls_extra: 0,
            cb_wnd_extra: 0,
            h_instance,
            h_icon: big_icon,
            h_cursor: cursor,
            hbr_background: bg_brush,
            lpsz_menu_name: ptr::null(),
            lpsz_class_name: power_class_name.as_ptr(),
        };

        let wc_sched = WNDCLASSW {
            style: 0,
            lpfn_wnd_proc: Some(sched_wnd_proc),
            cb_cls_extra: 0,
            cb_wnd_extra: 0,
            h_instance,
            h_icon: big_icon,
            h_cursor: cursor,
            hbr_background: bg_brush,
            lpsz_menu_name: ptr::null(),
            lpsz_class_name: sched_class_name.as_ptr(),
        };

        let _ = RegisterClassW(&wc_power);
        let _ = RegisterClassW(&wc_sched);

        if RegisterClassW(&wc_main) != 0 {
            let menu_bar = build_main_menu_bar();
            let has_menu = if menu_bar.is_null() { 0 } else { 1 };
            let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;
            let mut rc = RECT {
                left: 0,
                top: 0,
                right: scale(420),
                bottom: scale(436),
            };
            AdjustWindowRectEx(&mut rc, style, has_menu, 0);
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
                menu_bar,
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
                    let is_sys_key = msg.message == WM_SYSKEYDOWN
                        || msg.message == WM_SYSKEYUP
                        || msg.message == WM_SYSCHAR;
                    let active = GetActiveWindow();
                    if is_sys_key || active.is_null() || IsDialogMessageW(active, &mut msg) == 0 {
                        TranslateMessage(&msg);
                        DispatchMessageW(&msg);
                    }
                }
            } else if !menu_bar.is_null() {
                DestroyMenu(menu_bar);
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
