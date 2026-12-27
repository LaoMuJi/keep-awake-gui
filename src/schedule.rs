use std::ptr;
use std::sync::atomic::Ordering;

use crate::power::execute_shutdown;
use crate::refresh_status_label;
use crate::state::*;
use crate::tray::update_tray_tooltip;
use crate::win32::*;

pub fn remaining_shutdown_secs() -> Option<u64> {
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


// 定时关机逻辑（二级窗口 + 主窗口定时器）
pub unsafe fn sync_sched_controls() {
    let dlg = SCHED_DLG_HWND.load(Ordering::SeqCst) as HWND;
    if dlg.is_null() {
        return;
    }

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

pub unsafe fn update_sched_status_label() {
    let lbl = LBL_SCHED_STATUS_HWND.load(Ordering::SeqCst) as HWND;
    if lbl.is_null() {
        return;
    }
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

pub unsafe fn save_sched_draft_inputs() {
    let e_cd_h = EDIT_CD_HOUR_HWND.load(Ordering::SeqCst) as HWND;
    let e_cd_m = EDIT_CD_MIN_HWND.load(Ordering::SeqCst) as HWND;
    let e_at_h = EDIT_AT_HOUR_HWND.load(Ordering::SeqCst) as HWND;
    let e_at_m = EDIT_AT_MIN_HWND.load(Ordering::SeqCst) as HWND;

    if !e_cd_h.is_null() {
        if let EditNum::Value(v) = read_edit_num(e_cd_h) {
            LAST_CD_HOUR.store(v.min(720), Ordering::SeqCst);
        }
    }
    if !e_cd_m.is_null() {
        if let EditNum::Value(v) = read_edit_num(e_cd_m) {
            LAST_CD_MIN.store(v.min(9999), Ordering::SeqCst);
        }
    }
    if !e_at_h.is_null() {
        if let EditNum::Value(v) = read_edit_num(e_at_h) {
            if v <= 23 {
                LAST_AT_HOUR.store(v as i32, Ordering::SeqCst);
            }
        }
    }
    if !e_at_m.is_null() {
        if let EditNum::Value(v) = read_edit_num(e_at_m) {
            if v <= 59 {
                LAST_AT_MIN.store(v as i32, Ordering::SeqCst);
            }
        }
    }
}

pub unsafe fn start_scheduled_shutdown(dlg_hwnd: HWND) {
    let main = main_hwnd();
    if main.is_null() {
        return;
    }

    let now_st = now_local_st();
    let now_ft = match st_to_ft(&now_st) {
        Some(v) => v,
        None => {
            warn_box(dlg_hwnd, "获取系统时间失败，无法启动定时关机。");
            return;
        }
    };

    let target_ft = if SCHED_MODE.load(Ordering::SeqCst) == 0 {
        let hours = match read_edit_num(EDIT_CD_HOUR_HWND.load(Ordering::SeqCst) as HWND) {
            EditNum::Empty => 0,
            EditNum::Value(v) => v,
            EditNum::Invalid => {
                warn_box(dlg_hwnd, "倒计时小时数无效。");
                return;
            }
        };
        let mins = match read_edit_num(EDIT_CD_MIN_HWND.load(Ordering::SeqCst) as HWND) {
            EditNum::Empty => 0,
            EditNum::Value(v) => v,
            EditNum::Invalid => {
                warn_box(dlg_hwnd, "倒计时分钟数无效。");
                return;
            }
        };
        let total_mins = (hours as u64).saturating_mul(60).saturating_add(mins as u64);
        if total_mins == 0 {
            warn_box(dlg_hwnd, "请设置大于 0 的倒计时（小时或分钟）。");
            return;
        }
        if total_mins > MAX_COUNTDOWN_MINS {
            warn_box(dlg_hwnd, "倒计时最长支持 720 小时（30 天）。");
            return;
        }
        LAST_CD_HOUR.store(hours, Ordering::SeqCst);
        LAST_CD_MIN.store(mins, Ordering::SeqCst);
        now_ft.saturating_add(total_mins * 60 * TICKS_PER_SEC)
    } else {
        let hh = match read_edit_num(EDIT_AT_HOUR_HWND.load(Ordering::SeqCst) as HWND) {
            EditNum::Value(v) if v <= 23 => v,
            _ => {
                warn_box(dlg_hwnd, "请输入有效的目标小时（0–23）。");
                return;
            }
        };
        let mm = match read_edit_num(EDIT_AT_MIN_HWND.load(Ordering::SeqCst) as HWND) {
            EditNum::Empty => 0,
            EditNum::Value(v) if v <= 59 => v,
            _ => {
                warn_box(dlg_hwnd, "请输入有效的目标分钟（0–59）。");
                return;
            }
        };
        LAST_AT_HOUR.store(hh as i32, Ordering::SeqCst);
        LAST_AT_MIN.store(mm as i32, Ordering::SeqCst);

        let mut target_st = now_st;
        target_st.w_hour = hh as u16;
        target_st.w_minute = mm as u16;
        target_st.w_second = 0;
        target_st.w_milliseconds = 0;
        let mut ft = match st_to_ft(&target_st) {
            Some(v) => v,
            None => {
                warn_box(dlg_hwnd, "目标时间转换失败。");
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
    SetTimer(main, TIMER_SHUTDOWN_TICK, 1000, ptr::null());
    sync_sched_controls();
    update_sched_status_label();
    set_last_event(format!("{} 已设定定时关机（{}）", now_hms(), target_label));
    update_tray_tooltip(main);
    refresh_status_label();
}

pub unsafe fn cancel_scheduled_shutdown(main: HWND, event_note: &str) {
    KillTimer(main, TIMER_SHUTDOWN_TICK);
    SHUTDOWN_TARGET_FT.store(0, Ordering::SeqCst);
    LAST_TOOLTIP_MIN.store(u64::MAX, Ordering::SeqCst);
    set_sched_target_text(String::new());
    sync_sched_controls();
    update_sched_status_label();
    if !event_note.is_empty() {
        set_last_event(format!("{} {}", now_hms(), event_note));
    }
    update_tray_tooltip(main);
    refresh_status_label();
}

pub unsafe fn execute_scheduled_shutdown(main: HWND) {
    KillTimer(main, TIMER_SHUTDOWN_TICK);
    SHUTDOWN_TARGET_FT.store(0, Ordering::SeqCst);
    LAST_TOOLTIP_MIN.store(u64::MAX, Ordering::SeqCst);
    set_sched_target_text(String::new());
    sync_sched_controls();
    update_sched_status_label();
    execute_shutdown(main, "定时关机");
}

pub unsafe fn on_shutdown_timer_tick(main: HWND) {
    let target = SHUTDOWN_TARGET_FT.load(Ordering::SeqCst);
    if target == 0 {
        KillTimer(main, TIMER_SHUTDOWN_TICK);
        return;
    }

    let now = now_local_ft();
    if now >= target {
        let overdue_secs = (now - target) / TICKS_PER_SEC;
        if overdue_secs > OVERDUE_CANCEL_SECS {
            cancel_scheduled_shutdown(main, "定时关机已过期超过 5 分钟，已自动取消以防误关");
        } else {
            execute_scheduled_shutdown(main);
        }
        return;
    }

    let rem_secs = (target - now + TICKS_PER_SEC - 1) / TICKS_PER_SEC;
    update_sched_status_label();
    refresh_status_label();
    let rem_min = rem_secs / 60;
    if LAST_TOOLTIP_MIN.swap(rem_min, Ordering::SeqCst) != rem_min {
        update_tray_tooltip(main);
    }
}


// 二级窗口 2：定时关机设置
pub unsafe fn open_sched_settings_window(parent: HWND) {
    let existing = SCHED_DLG_HWND.load(Ordering::SeqCst) as HWND;
    if !existing.is_null() && IsWindow(existing) != 0 {
        sync_sched_controls();
        update_sched_status_label();
        ShowWindow(existing, SW_RESTORE);
        SetForegroundWindow(existing);
        return;
    }

    let h_instance = APP_INSTANCE.load(Ordering::SeqCst) as HINSTANCE;
    let class_name = to_wide(SCHED_DLG_CLASS_NAME);
    let title = to_wide("定时关机设置");
    let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU;
    let mut rc = RECT {
        left: 0,
        top: 0,
        right: scale(404),
        bottom: scale(190),
    };
    AdjustWindowRectEx(&mut rc, style, 0, 0);
    let win_w = rc.right - rc.left;
    let win_h = rc.bottom - rc.top;
    let (x, y) = center_window_pos(parent, win_w, win_h);

    let dlg = CreateWindowExW(
        0,
        class_name.as_ptr(),
        title.as_ptr(),
        style,
        x,
        y,
        win_w,
        win_h,
        parent,
        ptr::null_mut(),
        h_instance,
        ptr::null_mut(),
    );
    if !dlg.is_null() {
        SCHED_DLG_HWND.store(dlg as isize, Ordering::SeqCst);
        let big = APP_BIG_ICON.load(Ordering::SeqCst);
        let small = TRAY_ICON.load(Ordering::SeqCst);
        if big != 0 {
            SendMessageW(dlg, WM_SETICON, ICON_BIG, big as LPARAM);
        }
        if small != 0 {
            SendMessageW(dlg, WM_SETICON, ICON_SMALL, small as LPARAM);
        }
        sync_sched_controls();
        update_sched_status_label();
        ShowWindow(dlg, SW_SHOW);
        UpdateWindow(dlg);
        SetForegroundWindow(dlg);
    }
}

pub unsafe extern "system" fn sched_wnd_proc(
    hwnd: HWND,
    msg: u32,
    w_param: WPARAM,
    l_param: LPARAM,
) -> LRESULT {
    match msg {
        WM_CREATE => {
            let font = FONT_HANDLE.load(Ordering::SeqCst) as HFONT;
            let btn_cls = to_wide("BUTTON");
            let lbl_cls = to_wide("STATIC");
            let edit_cls = to_wide("EDIT");

            let grp_txt = to_wide("定时关机");
            let grp = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                grp_txt.as_ptr(),
                WS_CHILD | WS_VISIBLE | BS_GROUPBOX,
                scale(14),
                scale(12),
                scale(376),
                scale(164),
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
                scale(28),
                scale(38),
                scale(86),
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
                scale(28),
                scale(70),
                scale(86),
                scale(24),
                hwnd,
                ID_RADIO_AT_TIME as HMENU,
                ptr::null_mut(),
                ptr::null_mut(),
            );
            RADIO_AT_HWND.store(r_at as isize, Ordering::SeqCst);

            let cd_h_str = to_wide(&LAST_CD_HOUR.load(Ordering::SeqCst).to_string());
            let e_cd_h = CreateWindowExW(
                WS_EX_CLIENTEDGE,
                edit_cls.as_ptr(),
                cd_h_str.as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | WS_GROUP | ES_CENTER | ES_NUMBER,
                scale(116),
                scale(38),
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
                scale(168),
                scale(41),
                scale(36),
                scale(20),
                hwnd,
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
            );

            let cd_m_str = to_wide(&LAST_CD_MIN.load(Ordering::SeqCst).to_string());
            let e_cd_m = CreateWindowExW(
                WS_EX_CLIENTEDGE,
                edit_cls.as_ptr(),
                cd_m_str.as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | ES_CENTER | ES_NUMBER,
                scale(208),
                scale(38),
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
                scale(260),
                scale(41),
                scale(40),
                scale(20),
                hwnd,
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
            );

            let (init_hh, init_mm) = {
                let saved_h = LAST_AT_HOUR.load(Ordering::SeqCst);
                let saved_m = LAST_AT_MIN.load(Ordering::SeqCst);
                if saved_h >= 0 && saved_m >= 0 {
                    (saved_h as u16, saved_m as u16)
                } else {
                    let def_st = ft_to_st(now_local_ft() + 3600 * TICKS_PER_SEC)
                        .unwrap_or_else(|| now_local_st());
                    (def_st.w_hour, def_st.w_minute)
                }
            };
            let def_h = to_wide(&format!("{:02}", init_hh));
            let def_m = to_wide(&format!("{:02}", init_mm));

            let e_at_h = CreateWindowExW(
                WS_EX_CLIENTEDGE,
                edit_cls.as_ptr(),
                def_h.as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | ES_CENTER | ES_NUMBER,
                scale(116),
                scale(70),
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
                scale(166),
                scale(73),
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
                scale(184),
                scale(70),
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
                scale(238),
                scale(73),
                scale(142),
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
                scale(28),
                scale(104),
                scale(100),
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
                scale(104),
                scale(100),
                scale(28),
                hwnd,
                ID_BTN_SCHED_CANCEL as HMENU,
                ptr::null_mut(),
                ptr::null_mut(),
            );
            BTN_SCHED_CANCEL_HWND.store(b_cancel as isize, Ordering::SeqCst);

            let b_close_txt = to_wide("关闭");
            let b_close = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                b_close_txt.as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_PUSHBUTTON,
                scale(248),
                scale(104),
                scale(100),
                scale(28),
                hwnd,
                ID_BTN_SCHED_CLOSE as HMENU,
                ptr::null_mut(),
                ptr::null_mut(),
            );

            let sched_init = to_wide("未设置定时关机");
            let l_sched = CreateWindowExW(
                0,
                lbl_cls.as_ptr(),
                sched_init.as_ptr(),
                WS_CHILD | WS_VISIBLE | SS_LEFT,
                scale(28),
                scale(142),
                scale(350),
                scale(20),
                hwnd,
                ID_LBL_SCHED_STATUS as HMENU,
                ptr::null_mut(),
                ptr::null_mut(),
            );
            LBL_SCHED_STATUS_HWND.store(l_sched as isize, Ordering::SeqCst);

            if !font.is_null() {
                for ctrl in [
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
                    b_close,
                    l_sched,
                ] {
                    SendMessageW(ctrl, WM_SETFONT, font as WPARAM, 1);
                }
            }
            0
        }

        WM_CTLCOLORSTATIC => {
            let hdc = w_param as HDC;
            SetBkMode(hdc, TRANSPARENT);
            SetBkColor(hdc, GetSysColor(COLOR_BTNFACE));
            GetSysColorBrush(COLOR_BTNFACE) as LRESULT
        }

        WM_COMMAND => {
            let ctrl_id = (w_param & 0xFFFF) as isize;
            let notif = ((w_param >> 16) & 0xFFFF) as u16;
            if notif != BN_CLICKED {
                return 0;
            }
            match ctrl_id {
                ID_RADIO_COUNTDOWN => {
                    SCHED_MODE.store(0, Ordering::SeqCst);
                    sync_sched_controls();
                }
                ID_RADIO_AT_TIME => {
                    SCHED_MODE.store(1, Ordering::SeqCst);
                    sync_sched_controls();
                }
                ID_BTN_SCHED_START => start_scheduled_shutdown(hwnd),
                ID_BTN_SCHED_CANCEL => {
                    let main = main_hwnd();
                    if !main.is_null() {
                        cancel_scheduled_shutdown(main, "已取消定时关机");
                    }
                }
                ID_BTN_SCHED_CLOSE | IDCANCEL_CMD => {
                    DestroyWindow(hwnd);
                }
                _ => {}
            }
            0
        }

        WM_DESTROY => {
            save_sched_draft_inputs();
            SCHED_DLG_HWND.store(0, Ordering::SeqCst);
            RADIO_CD_HWND.store(0, Ordering::SeqCst);
            RADIO_AT_HWND.store(0, Ordering::SeqCst);
            EDIT_CD_HOUR_HWND.store(0, Ordering::SeqCst);
            EDIT_CD_MIN_HWND.store(0, Ordering::SeqCst);
            EDIT_AT_HOUR_HWND.store(0, Ordering::SeqCst);
            EDIT_AT_MIN_HWND.store(0, Ordering::SeqCst);
            BTN_SCHED_START_HWND.store(0, Ordering::SeqCst);
            BTN_SCHED_CANCEL_HWND.store(0, Ordering::SeqCst);
            LBL_SCHED_STATUS_HWND.store(0, Ordering::SeqCst);
            0
        }

        _ => DefWindowProcW(hwnd, msg, w_param, l_param),
    }
}

