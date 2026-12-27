use std::ffi::c_void;
use std::mem;
use std::ptr;
use std::sync::atomic::Ordering;

use crate::audio::{mute_for_screen_off, restore_mute_if_needed, UnmuteMode};
use crate::power_dlg::update_power_dlg_notice;
use crate::refresh_status_label;
use crate::state::*;
use crate::tray::update_tray_tooltip;
use crate::win32::*;

// 注册表读写空闲自动关机时间（持久化）
pub unsafe fn load_idle_shutdown_mins() -> u32 {
    let subkey = to_wide(REG_SUBKEY);
    let mut hkey: HKEY = ptr::null_mut();
    if RegOpenKeyExW(HKEY_CURRENT_USER, subkey.as_ptr(), 0, KEY_READ, &mut hkey) != 0 {
        return 0;
    }
    let val_name = to_wide(REG_VAL_IDLE_SHUTDOWN_MINS);
    let mut reg_type = 0u32;
    let mut data = 0u32;
    let mut size = mem::size_of::<u32>() as u32;
    let res = RegQueryValueExW(
        hkey,
        val_name.as_ptr(),
        ptr::null_mut(),
        &mut reg_type,
        (&mut data as *mut u32) as *mut u8,
        &mut size,
    );
    RegCloseKey(hkey);
    if res == 0 && reg_type == REG_DWORD {
        data.min(MAX_TIMEOUT_MINS)
    } else {
        0
    }
}

pub unsafe fn save_idle_shutdown_mins(mins: u32) -> Result<(), i32> {
    let subkey = to_wide(REG_SUBKEY);
    let mut hkey: HKEY = ptr::null_mut();
    let create_res = RegCreateKeyExW(
        HKEY_CURRENT_USER,
        subkey.as_ptr(),
        0,
        ptr::null(),
        REG_OPTION_NON_VOLATILE,
        KEY_WRITE,
        ptr::null(),
        &mut hkey,
        ptr::null_mut(),
    );
    if create_res != 0 {
        return Err(create_res);
    }
    let val_name = to_wide(REG_VAL_IDLE_SHUTDOWN_MINS);
    let data = mins.min(MAX_TIMEOUT_MINS);
    let set_res = RegSetValueExW(
        hkey,
        val_name.as_ptr(),
        0,
        REG_DWORD,
        (&data as *const u32) as *const u8,
        mem::size_of::<u32>() as u32,
    );
    RegCloseKey(hkey);
    if set_res != 0 {
        Err(set_res)
    } else {
        Ok(())
    }
}

pub unsafe fn apply_idle_shutdown_timer(main: HWND, mins: u32) {
    IDLE_SHUTDOWN_MINS.store(mins, Ordering::SeqCst);
    IDLE_SHUTDOWN_BASELINE_TICK.store(GetTickCount64(), Ordering::SeqCst);
    if !main.is_null() {
        if mins > 0 {
            SetTimer(main, TIMER_IDLE_CHECK, 1000, ptr::null());
        } else {
            KillTimer(main, TIMER_IDLE_CHECK);
        }
    }
}

// 系统电源方案读写（持久修改当前活动电源方案）
pub unsafe fn read_system_power_timeouts() -> Option<SystemPowerTimeouts> {
    let mut active_ptr: *mut GUID = ptr::null_mut();
    if PowerGetActiveScheme(ptr::null_mut(), &mut active_ptr) != ERROR_SUCCESS
        || active_ptr.is_null()
    {
        return None;
    }
    let scheme_guid = *active_ptr;
    LocalFree(active_ptr as *mut c_void);

    let read_pair = |sub: &GUID, setting: &GUID| -> Option<(u32, u32)> {
        let mut ac = 0u32;
        let mut dc = 0u32;
        if PowerReadACValueIndex(ptr::null_mut(), &scheme_guid, sub, setting, &mut ac)
            != ERROR_SUCCESS
        {
            return None;
        }
        if PowerReadDCValueIndex(ptr::null_mut(), &scheme_guid, sub, setting, &mut dc)
            != ERROR_SUCCESS
        {
            return None;
        }
        Some((ac, dc))
    };

    let (mut ac_display_secs, mut dc_display_secs) =
        read_pair(&GUID_VIDEO_SUBGROUP, &GUID_VIDEO_POWERDOWN_TIMEOUT)?;
    if let Some(backup) = *DISPLAY_TIMEOUT_BACKUP
        .lock()
        .unwrap_or_else(|e| e.into_inner())
    {
        if backup.scheme_guid == scheme_guid {
            ac_display_secs = backup.ac_seconds;
            dc_display_secs = backup.dc_seconds;
        }
    }

    let (ac_sleep_secs, dc_sleep_secs) =
        read_pair(&GUID_SLEEP_SUBGROUP, &GUID_STANDBY_TIMEOUT).unwrap_or((0, 0));
    let (ac_hibernate_secs, dc_hibernate_secs) =
        read_pair(&GUID_SLEEP_SUBGROUP, &GUID_HIBERNATE_TIMEOUT).unwrap_or((0, 0));

    Some(SystemPowerTimeouts {
        loaded: true,
        ac_display_secs,
        dc_display_secs,
        ac_sleep_secs,
        dc_sleep_secs,
        ac_hibernate_secs,
        dc_hibernate_secs,
    })
}

pub unsafe fn refresh_cached_power_timeouts() -> SystemPowerTimeouts {
    if let Some(t) = read_system_power_timeouts() {
        set_cached_power_timeouts(t);
        t
    } else {
        get_cached_power_timeouts()
    }
}

pub unsafe fn write_system_power_timeouts(
    ac_disp_mins: u32,
    dc_disp_mins: u32,
    ac_sleep_mins: u32,
    dc_sleep_mins: u32,
    ac_hib_mins: u32,
    dc_hib_mins: u32,
) -> Result<(), String> {
    let mut active_ptr: *mut GUID = ptr::null_mut();
    let res = PowerGetActiveScheme(ptr::null_mut(), &mut active_ptr);
    if res != ERROR_SUCCESS || active_ptr.is_null() {
        return Err(format!("获取当前 Windows 电源方案失败（错误码 {}）", res));
    }
    let scheme_guid = *active_ptr;
    LocalFree(active_ptr as *mut c_void);

    // 清理一键关屏临时息屏备份，避免后续覆盖用户新保存的息屏超时
    {
        let mut guard = DISPLAY_TIMEOUT_BACKUP
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        *guard = None;
    }

    let write_pair =
        |name: &str, sub: &GUID, setting: &GUID, ac_mins: u32, dc_mins: u32| -> Result<(), String> {
            let ac_secs = ac_mins.saturating_mul(60);
            let dc_secs = dc_mins.saturating_mul(60);
            let r1 = PowerWriteACValueIndex(ptr::null_mut(), &scheme_guid, sub, setting, ac_secs);
            if r1 != ERROR_SUCCESS {
                return Err(format!("写入{}（接通电源）失败（错误码 {}）", name, r1));
            }
            let r2 = PowerWriteDCValueIndex(ptr::null_mut(), &scheme_guid, sub, setting, dc_secs);
            if r2 != ERROR_SUCCESS {
                return Err(format!("写入{}（使用电池）失败（错误码 {}）", name, r2));
            }
            Ok(())
        };

    write_pair(
        "关闭显示器时间",
        &GUID_VIDEO_SUBGROUP,
        &GUID_VIDEO_POWERDOWN_TIMEOUT,
        ac_disp_mins,
        dc_disp_mins,
    )?;
    write_pair(
        "自动睡眠时间",
        &GUID_SLEEP_SUBGROUP,
        &GUID_STANDBY_TIMEOUT,
        ac_sleep_mins,
        dc_sleep_mins,
    )?;
    write_pair(
        "自动休眠时间",
        &GUID_SLEEP_SUBGROUP,
        &GUID_HIBERNATE_TIMEOUT,
        ac_hib_mins,
        dc_hib_mins,
    )?;

    let act = PowerSetActiveScheme(ptr::null_mut(), &scheme_guid);
    if act != ERROR_SUCCESS {
        return Err(format!("应用电源方案更改失败（错误码 {}）", act));
    }
    Ok(())
}

pub fn describe_active_sleep_conflict(t: &SystemPowerTimeouts) -> Option<String> {
    if !t.loaded {
        return None;
    }
    let has_sleep = t.ac_sleep_secs > 0 || t.dc_sleep_secs > 0;
    let has_hib = t.ac_hibernate_secs > 0 || t.dc_hibernate_secs > 0;
    if !has_sleep && !has_hib {
        return None;
    }
    let mut parts: Vec<String> = Vec::new();
    if has_sleep {
        parts.push(format!(
            "自动睡眠（电源 {} / 电池 {}）",
            format_timeout_secs(t.ac_sleep_secs),
            format_timeout_secs(t.dc_sleep_secs)
        ));
    }
    if has_hib {
        parts.push(format!(
            "自动休眠（电源 {} / 电池 {}）",
            format_timeout_secs(t.ac_hibernate_secs),
            format_timeout_secs(t.dc_hibernate_secs)
        ));
    }
    Some(parts.join("、"))
}


// 电源方案显示器超时临时修改与还原（用于一键彻底切断背光 D3）
pub unsafe fn set_temp_display_timeout_1s() -> bool {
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

pub unsafe fn restore_display_timeout() {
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


// 电源守护逻辑
pub unsafe fn set_system_power_request(enable: bool) {
    if enable {
        let mut req = SYSTEM_POWER_REQ.load(Ordering::SeqCst) as HANDLE;
        if req.is_null() || req == INVALID_HANDLE_VALUE {
            let reason = to_wide(POWER_REQUEST_REASON);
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

pub unsafe fn apply_sleep_state(hwnd: HWND, enable: bool, prompt_conflict: bool) -> bool {
    if enable && prompt_conflict {
        let t = refresh_cached_power_timeouts();
        if let Some(desc) = describe_active_sleep_conflict(&t) {
            let msg = format!(
                "冲突提示：当前系统电源方案已设置 {}。\r\n\r\n开启「禁止休眠 / 睡眠」后，程序运行期间上述自动睡眠/休眠将不会生效。\r\n\r\n是否继续开启「禁止休眠 / 睡眠」？",
                desc
            );
            if !ask_yes_no_warn(hwnd, &msg) {
                set_checkbox_ui(
                    CHK_SLEEP_HWND.load(Ordering::SeqCst) as HWND,
                    PREVENT_SLEEP.load(Ordering::SeqCst),
                );
                return false;
            }
        }
    }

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
    update_power_dlg_notice(None);
    true
}

pub unsafe fn apply_shutdown_state(hwnd: HWND, enable: bool, prompt_conflict: bool) -> bool {
    if enable && prompt_conflict {
        let idle_mins = IDLE_SHUTDOWN_MINS.load(Ordering::SeqCst);
        if idle_mins > 0 {
            let msg = format!(
                "冲突提示：当前已设置空闲自动关机（{} 分钟）。\r\n\r\n开启「禁止关机 / 重启」后，空闲自动关机将暂停生效。\r\n\r\n是否继续开启「禁止关机 / 重启」？",
                idle_mins
            );
            if !ask_yes_no_warn(hwnd, &msg) {
                set_checkbox_ui(
                    CHK_SHUTDOWN_HWND.load(Ordering::SeqCst) as HWND,
                    PREVENT_SHUTDOWN.load(Ordering::SeqCst),
                );
                return false;
            }
        }
    }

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
        IDLE_SHUTDOWN_BASELINE_TICK.store(GetTickCount64(), Ordering::SeqCst);
    }

    PREVENT_SHUTDOWN.store(enable, Ordering::SeqCst);
    set_checkbox_ui(CHK_SHUTDOWN_HWND.load(Ordering::SeqCst) as HWND, enable);
    update_tray_tooltip(hwnd);
    refresh_status_label();
    update_power_dlg_notice(None);
    true
}

pub unsafe fn trigger_screen_off(hwnd: HWND) {
    KillTimer(hwnd, TIMER_SCREEN_OFF);
    KillTimer(hwnd, TIMER_SCREEN_OFF_VERIFY);
    let muted_now = mute_for_screen_off(hwnd);
    SCREEN_SAW_OFF.store(false, Ordering::SeqCst);
    SCREEN_OFF_VERIFY_STAGE.store(0, Ordering::SeqCst);
    SCREEN_OFF_TRIGGER_TICK.store(GetTickCount64(), Ordering::SeqCst);

    if muted_now {
        set_last_event(format!(
            "{} 1 秒后关闭屏幕（已自动静音，请松开鼠标/键盘）",
            now_hms()
        ));
    } else {
        set_last_event(format!("{} 1 秒后关闭屏幕（请松开鼠标/键盘）", now_hms()));
    }
    refresh_status_label();
    SetTimer(hwnd, TIMER_SCREEN_OFF, 1200, ptr::null());
}

pub unsafe fn on_screen_off_timer(hwnd: HWND) {
    KillTimer(hwnd, TIMER_SCREEN_OFF);
    if SCREEN_SAW_OFF.load(Ordering::SeqCst) {
        return;
    }

    if set_temp_display_timeout_1s() {
        SCREEN_OFF_VERIFY_STAGE.store(1, Ordering::SeqCst);
        SetTimer(hwnd, TIMER_SCREEN_OFF_VERIFY, 4500, ptr::null());
    } else {
        SCREEN_OFF_VERIFY_STAGE.store(2, Ordering::SeqCst);
        DefWindowProcW(hwnd, WM_SYSCOMMAND, SC_MONITORPOWER, 2);
        SetTimer(hwnd, TIMER_SCREEN_OFF_VERIFY, 3500, ptr::null());
    }
}

pub unsafe fn on_screen_off_verify_timer(hwnd: HWND) {
    KillTimer(hwnd, TIMER_SCREEN_OFF_VERIFY);
    if SCREEN_SAW_OFF.load(Ordering::SeqCst) {
        SCREEN_OFF_VERIFY_STAGE.store(0, Ordering::SeqCst);
        return;
    }

    let stage = SCREEN_OFF_VERIFY_STAGE.load(Ordering::SeqCst);
    if stage == 1 {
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

// 关机执行与空闲自动关机检测
pub unsafe fn enable_shutdown_privilege() -> Result<(), u32> {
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

pub unsafe fn execute_shutdown(hwnd: HWND, reason_label: &str) {
    restore_display_timeout();
    let mute_note = format!("{}前自动恢复声音", reason_label);
    restore_mute_if_needed(hwnd, &mute_note, UnmuteMode::FinalBestEffort);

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
            apply_shutdown_state(hwnd, true, false);
        }
        let msg = format!(
            "{}执行失败（错误码 {}，可尝试管理员运行）",
            reason_label, err
        );
        set_last_event(format!("{} {}", now_hms(), msg));
        update_tray_tooltip(hwnd);
        refresh_status_label();
        warn_box(hwnd, &msg);
    }
}

pub unsafe fn on_idle_check_timer(hwnd: HWND) {
    let mins = IDLE_SHUTDOWN_MINS.load(Ordering::SeqCst);
    if mins == 0 {
        KillTimer(hwnd, TIMER_IDLE_CHECK);
        return;
    }
    if PREVENT_SHUTDOWN.load(Ordering::SeqCst) || ALLOW_SELF_SHUTDOWN.load(Ordering::SeqCst) {
        return;
    }

    let mut lii = LASTINPUTINFO {
        cb_size: mem::size_of::<LASTINPUTINFO>() as u32,
        dw_time: 0,
    };
    if GetLastInputInfo(&mut lii) == 0 {
        return;
    }

    let input_idle_secs = (GetTickCount().wrapping_sub(lii.dw_time) / 1000) as u64;
    let baseline = IDLE_SHUTDOWN_BASELINE_TICK.load(Ordering::SeqCst);
    let since_baseline_secs = GetTickCount64().saturating_sub(baseline) / 1000;
    let effective_idle_secs = input_idle_secs.min(since_baseline_secs);
    let target_secs = (mins as u64).saturating_mul(60);

    if effective_idle_secs >= target_secs {
        IDLE_SHUTDOWN_BASELINE_TICK.store(GetTickCount64(), Ordering::SeqCst);
        execute_shutdown(hwnd, "空闲超时自动关机");
    }
}

