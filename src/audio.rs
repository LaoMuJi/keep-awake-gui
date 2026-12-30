use std::ffi::c_void;
use std::mem;
use std::ptr;
use std::sync::atomic::Ordering;

use crate::refresh_status_label;
use crate::state::*;
use crate::win32::*;

#[derive(Clone, Copy)]
pub enum UnmuteMode {
    AutoRetry,
    FinalBestEffort,
}


pub fn format_audio_err(prefix: &str, hr: i32) -> String {
    if hr == HRESULT_ERROR_NOT_FOUND {
        format!("{}：未找到默认播放设备（0x{:08X}）", prefix, hr as u32)
    } else {
        format!("{}（0x{:08X}）", prefix, hr as u32)
    }
}

pub fn mute_status_text() -> &'static str {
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


// Core Audio COM 静音控制
pub unsafe fn com_release(obj: *mut c_void) {
    if !obj.is_null() {
        let vtbl = *(obj as *const *const *const c_void);
        let release: unsafe extern "system" fn(*mut c_void) -> u32 = mem::transmute(*vtbl.add(2));
        release(obj);
    }
}

pub unsafe fn get_device_id(device: *mut c_void) -> Option<String> {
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

pub unsafe fn get_device_state(device: *mut c_void) -> Result<u32, i32> {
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

pub unsafe fn with_endpoint_volume<F, R>(device_id: Option<&str>, f: F) -> Result<R, i32>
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

pub unsafe fn get_default_render_device_id() -> Option<String> {
    with_endpoint_volume(None, |device, _| Ok(get_device_id(device)))
        .ok()
        .flatten()
}

pub unsafe fn check_device_active_state(device_id: &str) -> Option<bool> {
    let mut enumerator: *mut c_void = ptr::null_mut();
    let hr = CoCreateInstance(
        &CLSID_MMDEVICE_ENUMERATOR,
        ptr::null_mut(),
        CLSCTX_INPROC_SERVER,
        &IID_IMMDEVICE_ENUMERATOR,
        &mut enumerator,
    );
    if hr < 0 || enumerator.is_null() {
        return None;
    }

    let mut device: *mut c_void = ptr::null_mut();
    let enum_vtbl = *(enumerator as *const *const *const c_void);
    let wide_id = to_wide(device_id);
    let get_device: unsafe extern "system" fn(
        *mut c_void,
        *const u16,
        *mut *mut c_void,
    ) -> i32 = mem::transmute(*enum_vtbl.add(5));
    let hr_dev = get_device(enumerator, wide_id.as_ptr(), &mut device);
    if hr_dev < 0 || device.is_null() {
        com_release(enumerator);
        return None;
    }

    let active = get_device_state(device)
        .ok()
        .map(|s| s == DEVICE_STATE_ACTIVE);
    com_release(device);
    com_release(enumerator);
    active
}

pub unsafe fn mute_for_screen_off(hwnd: HWND) -> bool {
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

pub unsafe fn restore_mute_if_needed(hwnd: HWND, reason: &str, mode: UnmuteMode) {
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
                    set_last_event(format!(
                        "{} {}",
                        now_hms(),
                        format_audio_err("恢复声音失败", hr)
                    ));
                }
            }
            UnmuteMode::FinalBestEffort => {
                KillTimer(hwnd, TIMER_UNMUTE_RETRY);
                MUTED_BY_APP.store(false, Ordering::SeqCst);
                UNMUTE_PENDING.store(false, Ordering::SeqCst);
                UNMUTE_RETRY_COUNT.store(0, Ordering::SeqCst);
                set_muted_device_id(None);
                set_last_event(format!(
                    "{} {}",
                    now_hms(),
                    format_audio_err("恢复声音失败", hr)
                ));
            }
        },
    }
    refresh_status_label();
}

