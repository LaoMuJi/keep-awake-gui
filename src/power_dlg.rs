use std::ptr;
use std::sync::atomic::Ordering;

use crate::power::{
    apply_idle_shutdown_timer, apply_shutdown_state, apply_sleep_state,
    refresh_cached_power_timeouts, save_idle_shutdown_mins, write_system_power_timeouts,
};
use crate::refresh_status_label;
use crate::state::*;
use crate::tray::update_tray_tooltip;
use crate::win32::*;

// 二级窗口 1：电源与休眠时间设置
pub unsafe fn update_power_dlg_notice(custom_prefix: Option<&str>) {
    let lbl = LBL_POWER_CONFLICT_HWND.load(Ordering::SeqCst) as HWND;
    if lbl.is_null() {
        return;
    }

    let prevent_sleep = PREVENT_SLEEP.load(Ordering::SeqCst);
    let prevent_shut = PREVENT_SHUTDOWN.load(Ordering::SeqCst);
    let t = get_cached_power_timeouts();
    let idle_mins = IDLE_SHUTDOWN_MINS.load(Ordering::SeqCst);

    let mut notes: Vec<String> = Vec::new();
    if let Some(prefix) = custom_prefix {
        notes.push(prefix.to_string());
    }

    if prevent_sleep {
        if t.loaded && (t.ac_sleep_secs > 0 || t.dc_sleep_secs > 0 || t.ac_hibernate_secs > 0 || t.dc_hibernate_secs > 0) {
            notes.push("⚠ 冲突：主界面已开启「禁止休眠 / 睡眠」，自动睡眠与休眠暂不生效".to_string());
        } else {
            notes.push("提示：主界面当前已开启「禁止休眠 / 睡眠」".to_string());
        }
    }

    if prevent_shut && idle_mins > 0 {
        notes.push("⚠ 冲突：主界面已开启「禁止关机 / 重启」，空闲自动关机暂不生效".to_string());
    }

    if notes.is_empty() {
        let power_src = if is_on_ac_power() {
            "接通电源（AC）"
        } else {
            "使用电池（DC）"
        };
        notes.push(format!("当前供电：{} | 无策略冲突", power_src));
    }

    set_ctrl_text(lbl, &notes.join("\r\n"));
}

pub unsafe fn populate_power_dlg_fields() {
    let t = refresh_cached_power_timeouts();
    if t.loaded {
        set_ctrl_text(
            EDIT_AC_DISP_HWND.load(Ordering::SeqCst) as HWND,
            &secs_to_edit_mins(t.ac_display_secs).to_string(),
        );
        set_ctrl_text(
            EDIT_DC_DISP_HWND.load(Ordering::SeqCst) as HWND,
            &secs_to_edit_mins(t.dc_display_secs).to_string(),
        );
        set_ctrl_text(
            EDIT_AC_SLEEP_HWND.load(Ordering::SeqCst) as HWND,
            &secs_to_edit_mins(t.ac_sleep_secs).to_string(),
        );
        set_ctrl_text(
            EDIT_DC_SLEEP_HWND.load(Ordering::SeqCst) as HWND,
            &secs_to_edit_mins(t.dc_sleep_secs).to_string(),
        );
        set_ctrl_text(
            EDIT_AC_HIB_HWND.load(Ordering::SeqCst) as HWND,
            &secs_to_edit_mins(t.ac_hibernate_secs).to_string(),
        );
        set_ctrl_text(
            EDIT_DC_HIB_HWND.load(Ordering::SeqCst) as HWND,
            &secs_to_edit_mins(t.dc_hibernate_secs).to_string(),
        );
    }
    set_ctrl_text(
        EDIT_IDLE_SHUT_HWND.load(Ordering::SeqCst) as HWND,
        &IDLE_SHUTDOWN_MINS.load(Ordering::SeqCst).to_string(),
    );
    update_power_dlg_notice(None);
}

pub unsafe fn read_power_minutes_field(dlg: HWND, ctrl_hwnd: HWND, label: &str) -> Option<u32> {
    match read_edit_num(ctrl_hwnd) {
        EditNum::Empty => Some(0),
        EditNum::Value(v) if v <= MAX_TIMEOUT_MINS => Some(v),
        EditNum::Value(_) => {
            warn_box(
                dlg,
                &format!("{}不能超过 {} 分钟（30 天）。", label, MAX_TIMEOUT_MINS),
            );
            None
        }
        EditNum::Invalid => {
            warn_box(dlg, &format!("{}输入无效，请填写非负整数分钟。", label));
            None
        }
    }
}

pub unsafe fn apply_power_dlg_settings(dlg: HWND) {
    let ac_disp = match read_power_minutes_field(
        dlg,
        EDIT_AC_DISP_HWND.load(Ordering::SeqCst) as HWND,
        "关闭显示器（接通电源）",
    ) {
        Some(v) => v,
        None => return,
    };
    let dc_disp = match read_power_minutes_field(
        dlg,
        EDIT_DC_DISP_HWND.load(Ordering::SeqCst) as HWND,
        "关闭显示器（使用电池）",
    ) {
        Some(v) => v,
        None => return,
    };
    let ac_sleep = match read_power_minutes_field(
        dlg,
        EDIT_AC_SLEEP_HWND.load(Ordering::SeqCst) as HWND,
        "自动睡眠（接通电源）",
    ) {
        Some(v) => v,
        None => return,
    };
    let dc_sleep = match read_power_minutes_field(
        dlg,
        EDIT_DC_SLEEP_HWND.load(Ordering::SeqCst) as HWND,
        "自动睡眠（使用电池）",
    ) {
        Some(v) => v,
        None => return,
    };
    let ac_hib = match read_power_minutes_field(
        dlg,
        EDIT_AC_HIB_HWND.load(Ordering::SeqCst) as HWND,
        "自动休眠（接通电源）",
    ) {
        Some(v) => v,
        None => return,
    };
    let dc_hib = match read_power_minutes_field(
        dlg,
        EDIT_DC_HIB_HWND.load(Ordering::SeqCst) as HWND,
        "自动休眠（使用电池）",
    ) {
        Some(v) => v,
        None => return,
    };
    let idle_shut = match read_power_minutes_field(
        dlg,
        EDIT_IDLE_SHUT_HWND.load(Ordering::SeqCst) as HWND,
        "空闲自动关机时间",
    ) {
        Some(v) => v,
        None => return,
    };

    let main = main_hwnd();
    let mut disable_prevent_sleep = false;
    let mut disable_prevent_shut = false;

    if PREVENT_SLEEP.load(Ordering::SeqCst)
        && (ac_sleep > 0 || dc_sleep > 0 || ac_hib > 0 || dc_hib > 0)
    {
        let msg = "冲突提示：当前主界面已开启「禁止休眠 / 睡眠」，程序运行期间系统将不会按新设定的睡眠/休眠时间自动休眠。\r\n\r\n是否同时关闭「禁止休眠 / 睡眠」以让新设置生效？\r\n• 是：关闭「禁止休眠 / 睡眠」并写入保存\r\n• 否：保留「禁止休眠 / 睡眠」，仅写入保存\r\n• 取消：返回修改";
        match ask_yes_no_cancel_warn(dlg, msg) {
            IDYES_RES => disable_prevent_sleep = true,
            IDCANCEL_RES => return,
            _ => {}
        }
    }

    if PREVENT_SHUTDOWN.load(Ordering::SeqCst) && idle_shut > 0 {
        let msg = "冲突提示：当前主界面已开启「禁止关机 / 重启」，空闲自动关机将处于暂停状态。\r\n\r\n是否同时关闭「禁止关机 / 重启」以允许空闲自动关机生效？\r\n• 是：关闭「禁止关机 / 重启」并保存\r\n• 否：保留「禁止关机 / 重启」，仅保存\r\n• 取消：返回修改";
        match ask_yes_no_cancel_warn(dlg, msg) {
            IDYES_RES => disable_prevent_shut = true,
            IDCANCEL_RES => return,
            _ => {}
        }
    }

    if let Err(err) =
        write_system_power_timeouts(ac_disp, dc_disp, ac_sleep, dc_sleep, ac_hib, dc_hib)
    {
        warn_box(dlg, &err);
        return;
    }

    if let Err(reg_err) = save_idle_shutdown_mins(idle_shut) {
        warn_box(
            dlg,
            &format!(
                "系统电源方案已保存，但保存空闲自动关机配置到注册表失败（错误码 {}）。",
                reg_err
            ),
        );
    }

    apply_idle_shutdown_timer(main, idle_shut);
    if disable_prevent_sleep && !main.is_null() {
        apply_sleep_state(main, false, false);
    }
    if disable_prevent_shut && !main.is_null() {
        apply_shutdown_state(main, false, false);
    }

    refresh_cached_power_timeouts();
    set_last_event(format!("{} 已持久保存系统电源与空闲关机设置", now_hms()));
    if !main.is_null() {
        update_tray_tooltip(main);
    }
    refresh_status_label();
    populate_power_dlg_fields();
    update_power_dlg_notice(Some("✓ 已直接写入当前 Windows 电源方案并保存"));
}

pub unsafe fn open_power_settings_window(parent: HWND) {
    let existing = POWER_DLG_HWND.load(Ordering::SeqCst) as HWND;
    if !existing.is_null() && IsWindow(existing) != 0 {
        populate_power_dlg_fields();
        ShowWindow(existing, SW_RESTORE);
        SetForegroundWindow(existing);
        return;
    }

    let h_instance = APP_INSTANCE.load(Ordering::SeqCst) as HINSTANCE;
    let class_name = to_wide(POWER_DLG_CLASS_NAME);
    let title = to_wide("电源与休眠时间设置");
    let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU;
    let mut rc = RECT {
        left: 0,
        top: 0,
        right: scale(456),
        bottom: scale(330),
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
        POWER_DLG_HWND.store(dlg as isize, Ordering::SeqCst);
        let big = APP_BIG_ICON.load(Ordering::SeqCst);
        let small = TRAY_ICON.load(Ordering::SeqCst);
        if big != 0 {
            SendMessageW(dlg, WM_SETICON, ICON_BIG, big as LPARAM);
        }
        if small != 0 {
            SendMessageW(dlg, WM_SETICON, ICON_SMALL, small as LPARAM);
        }
        populate_power_dlg_fields();
        ShowWindow(dlg, SW_SHOW);
        UpdateWindow(dlg);
        SetForegroundWindow(dlg);
    }
}

pub unsafe extern "system" fn power_wnd_proc(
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

            let tip_txt = to_wide("直接修改当前 Windows 电源方案（填 0 表示“从不 / 关闭”）");
            let l_tip = CreateWindowExW(
                0,
                lbl_cls.as_ptr(),
                tip_txt.as_ptr(),
                WS_CHILD | WS_VISIBLE | SS_LEFT,
                scale(20),
                scale(14),
                scale(416),
                scale(20),
                hwnd,
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
            );

            let h_ac_txt = to_wide("接通电源 (分)");
            let l_h_ac = CreateWindowExW(
                0,
                lbl_cls.as_ptr(),
                h_ac_txt.as_ptr(),
                WS_CHILD | WS_VISIBLE | SS_CENTER,
                scale(190),
                scale(42),
                scale(96),
                scale(20),
                hwnd,
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
            );

            let h_dc_txt = to_wide("使用电池 (分)");
            let l_h_dc = CreateWindowExW(
                0,
                lbl_cls.as_ptr(),
                h_dc_txt.as_ptr(),
                WS_CHILD | WS_VISIBLE | SS_CENTER,
                scale(304),
                scale(42),
                scale(96),
                scale(20),
                hwnd,
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
            );

            let zero = to_wide("0");

            let r1_txt = to_wide("关闭显示器（息屏）：");
            let l_r1 = CreateWindowExW(
                0,
                lbl_cls.as_ptr(),
                r1_txt.as_ptr(),
                WS_CHILD | WS_VISIBLE | SS_LEFT,
                scale(20),
                scale(71),
                scale(164),
                scale(22),
                hwnd,
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
            );
            let e_ac_disp = CreateWindowExW(
                WS_EX_CLIENTEDGE,
                edit_cls.as_ptr(),
                zero.as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | ES_CENTER | ES_NUMBER,
                scale(204),
                scale(68),
                scale(68),
                scale(24),
                hwnd,
                ID_EDIT_AC_DISP as HMENU,
                ptr::null_mut(),
                ptr::null_mut(),
            );
            SendMessageW(e_ac_disp, EM_SETLIMITTEXT, 5, 0);
            EDIT_AC_DISP_HWND.store(e_ac_disp as isize, Ordering::SeqCst);

            let e_dc_disp = CreateWindowExW(
                WS_EX_CLIENTEDGE,
                edit_cls.as_ptr(),
                zero.as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | ES_CENTER | ES_NUMBER,
                scale(318),
                scale(68),
                scale(68),
                scale(24),
                hwnd,
                ID_EDIT_DC_DISP as HMENU,
                ptr::null_mut(),
                ptr::null_mut(),
            );
            SendMessageW(e_dc_disp, EM_SETLIMITTEXT, 5, 0);
            EDIT_DC_DISP_HWND.store(e_dc_disp as isize, Ordering::SeqCst);

            let r2_txt = to_wide("系统自动睡眠：");
            let l_r2 = CreateWindowExW(
                0,
                lbl_cls.as_ptr(),
                r2_txt.as_ptr(),
                WS_CHILD | WS_VISIBLE | SS_LEFT,
                scale(20),
                scale(105),
                scale(164),
                scale(22),
                hwnd,
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
            );
            let e_ac_sleep = CreateWindowExW(
                WS_EX_CLIENTEDGE,
                edit_cls.as_ptr(),
                zero.as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | ES_CENTER | ES_NUMBER,
                scale(204),
                scale(102),
                scale(68),
                scale(24),
                hwnd,
                ID_EDIT_AC_SLEEP as HMENU,
                ptr::null_mut(),
                ptr::null_mut(),
            );
            SendMessageW(e_ac_sleep, EM_SETLIMITTEXT, 5, 0);
            EDIT_AC_SLEEP_HWND.store(e_ac_sleep as isize, Ordering::SeqCst);

            let e_dc_sleep = CreateWindowExW(
                WS_EX_CLIENTEDGE,
                edit_cls.as_ptr(),
                zero.as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | ES_CENTER | ES_NUMBER,
                scale(318),
                scale(102),
                scale(68),
                scale(24),
                hwnd,
                ID_EDIT_DC_SLEEP as HMENU,
                ptr::null_mut(),
                ptr::null_mut(),
            );
            SendMessageW(e_dc_sleep, EM_SETLIMITTEXT, 5, 0);
            EDIT_DC_SLEEP_HWND.store(e_dc_sleep as isize, Ordering::SeqCst);

            let r3_txt = to_wide("系统自动休眠：");
            let l_r3 = CreateWindowExW(
                0,
                lbl_cls.as_ptr(),
                r3_txt.as_ptr(),
                WS_CHILD | WS_VISIBLE | SS_LEFT,
                scale(20),
                scale(139),
                scale(164),
                scale(22),
                hwnd,
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
            );
            let e_ac_hib = CreateWindowExW(
                WS_EX_CLIENTEDGE,
                edit_cls.as_ptr(),
                zero.as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | ES_CENTER | ES_NUMBER,
                scale(204),
                scale(136),
                scale(68),
                scale(24),
                hwnd,
                ID_EDIT_AC_HIB as HMENU,
                ptr::null_mut(),
                ptr::null_mut(),
            );
            SendMessageW(e_ac_hib, EM_SETLIMITTEXT, 5, 0);
            EDIT_AC_HIB_HWND.store(e_ac_hib as isize, Ordering::SeqCst);

            let e_dc_hib = CreateWindowExW(
                WS_EX_CLIENTEDGE,
                edit_cls.as_ptr(),
                zero.as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | ES_CENTER | ES_NUMBER,
                scale(318),
                scale(136),
                scale(68),
                scale(24),
                hwnd,
                ID_EDIT_DC_HIB as HMENU,
                ptr::null_mut(),
                ptr::null_mut(),
            );
            SendMessageW(e_dc_hib, EM_SETLIMITTEXT, 5, 0);
            EDIT_DC_HIB_HWND.store(e_dc_hib as isize, Ordering::SeqCst);

            let empty = to_wide("");
            let sep = CreateWindowExW(
                0,
                lbl_cls.as_ptr(),
                empty.as_ptr(),
                WS_CHILD | WS_VISIBLE | SS_ETCHEDHORZ,
                scale(20),
                scale(171),
                scale(416),
                scale(2),
                hwnd,
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
            );

            let r4_txt = to_wide("空闲自动关机：");
            let l_r4 = CreateWindowExW(
                0,
                lbl_cls.as_ptr(),
                r4_txt.as_ptr(),
                WS_CHILD | WS_VISIBLE | SS_LEFT,
                scale(20),
                scale(186),
                scale(164),
                scale(22),
                hwnd,
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
            );
            let e_idle = CreateWindowExW(
                WS_EX_CLIENTEDGE,
                edit_cls.as_ptr(),
                zero.as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | ES_CENTER | ES_NUMBER,
                scale(204),
                scale(183),
                scale(68),
                scale(24),
                hwnd,
                ID_EDIT_IDLE_SHUT as HMENU,
                ptr::null_mut(),
                ptr::null_mut(),
            );
            SendMessageW(e_idle, EM_SETLIMITTEXT, 5, 0);
            EDIT_IDLE_SHUT_HWND.store(e_idle as isize, Ordering::SeqCst);

            let idle_unit_txt = to_wide("分钟（无操作触发）");
            let l_idle_unit = CreateWindowExW(
                0,
                lbl_cls.as_ptr(),
                idle_unit_txt.as_ptr(),
                WS_CHILD | WS_VISIBLE | SS_LEFT,
                scale(278),
                scale(186),
                scale(142),
                scale(22),
                hwnd,
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
            );

            let l_notice = CreateWindowExW(
                0,
                lbl_cls.as_ptr(),
                empty.as_ptr(),
                WS_CHILD | WS_VISIBLE | SS_LEFT,
                scale(20),
                scale(214),
                scale(416),
                scale(64),
                hwnd,
                ID_LBL_POWER_CONFLICT as HMENU,
                ptr::null_mut(),
                ptr::null_mut(),
            );
            LBL_POWER_CONFLICT_HWND.store(l_notice as isize, Ordering::SeqCst);

            let b_apply_txt = to_wide("应用并保存");
            let b_apply = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                b_apply_txt.as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_PUSHBUTTON,
                scale(20),
                scale(286),
                scale(132),
                scale(30),
                hwnd,
                ID_BTN_POWER_APPLY as HMENU,
                ptr::null_mut(),
                ptr::null_mut(),
            );

            let b_ref_txt = to_wide("刷新系统当前值");
            let b_ref = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                b_ref_txt.as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_PUSHBUTTON,
                scale(162),
                scale(286),
                scale(138),
                scale(30),
                hwnd,
                ID_BTN_POWER_REFRESH as HMENU,
                ptr::null_mut(),
                ptr::null_mut(),
            );

            let b_close_txt = to_wide("关闭");
            let b_close = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                b_close_txt.as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_PUSHBUTTON,
                scale(310),
                scale(286),
                scale(126),
                scale(30),
                hwnd,
                ID_BTN_POWER_CLOSE as HMENU,
                ptr::null_mut(),
                ptr::null_mut(),
            );

            if !font.is_null() {
                for ctrl in [
                    l_tip,
                    l_h_ac,
                    l_h_dc,
                    l_r1,
                    e_ac_disp,
                    e_dc_disp,
                    l_r2,
                    e_ac_sleep,
                    e_dc_sleep,
                    l_r3,
                    e_ac_hib,
                    e_dc_hib,
                    sep,
                    l_r4,
                    e_idle,
                    l_idle_unit,
                    l_notice,
                    b_apply,
                    b_ref,
                    b_close,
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
                ID_BTN_POWER_APPLY => apply_power_dlg_settings(hwnd),
                ID_BTN_POWER_REFRESH => {
                    populate_power_dlg_fields();
                    refresh_status_label();
                    update_power_dlg_notice(Some("已重新读取当前 Windows 电源方案"));
                }
                ID_BTN_POWER_CLOSE | IDCANCEL_CMD => {
                    DestroyWindow(hwnd);
                }
                _ => {}
            }
            0
        }

        WM_DESTROY => {
            POWER_DLG_HWND.store(0, Ordering::SeqCst);
            EDIT_AC_DISP_HWND.store(0, Ordering::SeqCst);
            EDIT_DC_DISP_HWND.store(0, Ordering::SeqCst);
            EDIT_AC_SLEEP_HWND.store(0, Ordering::SeqCst);
            EDIT_DC_SLEEP_HWND.store(0, Ordering::SeqCst);
            EDIT_AC_HIB_HWND.store(0, Ordering::SeqCst);
            EDIT_DC_HIB_HWND.store(0, Ordering::SeqCst);
            EDIT_IDLE_SHUT_HWND.store(0, Ordering::SeqCst);
            LBL_POWER_CONFLICT_HWND.store(0, Ordering::SeqCst);
            0
        }

        _ => DefWindowProcW(hwnd, msg, w_param, l_param),
    }
}

