//! hb_rtc.c — read and set current date/time through the OS clock
//! service.

use core::{ffi::c_void, mem::transmute};

use crate::hb_diag::{ERROR_RTC_TMGR_ISNULL, WARNING_RTC_SET_WRONG_DATE, WARNING_RTC_SET_WRONG_TIME, hb_exception, hb_warn};

const TIME_MANAGER_INSTANCE_ADDR: usize = 0x0842bf60 | 1;
const TIME_MANAGER_VTABLE_GET_TIME_OFFSET_INDEX: usize = 0x38 / 4;
const TIME_MANAGER_VTABLE_SET_TIME_OFFSET_INDEX: usize = 0x34 / 4;

type TimeInstFn = extern "C" fn() -> *mut c_void;
type TimeGetFn = extern "C"  fn(*mut u8, *mut c_void);
type TimeSetFn = extern "C" fn(*mut c_void, *mut u8);

/// Struct for datetime representing
pub struct HbRtcTime {
    pub seconds: u8,
    pub minutes: u8,
    pub hours: u8,
    pub day_of_month: u8,
    pub month: u8,
    pub year: u16,
    pub weekday: u8,
}

fn days_in_month(year: u16, month: u8) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if year % 4 == 0 {
                29
            } else {
                28
            }
        },
        _ => 0,
    }
}

fn date_validation(year: u16, month: u8, day: u8, hour: u8, minute: u8, second: u8) -> bool {
    let valid_days = days_in_month(year, month);

    if day < 1 || day > valid_days || year < 2000 || year >= 2100 || month < 1 || month > 12 {
        let v = u32::from(year) << 16 | u32::from(month) << 8 | u32::from(day);
        hb_warn(WARNING_RTC_SET_WRONG_DATE, v);
        return false;
    }

    if hour > 23 || minute > 59 || second > 59 {
        let v = u32::from(hour) << 16 | u32::from(minute) << 8 | u32::from(second);
        hb_warn(WARNING_RTC_SET_WRONG_TIME, v);
        return false;
    }

    true
}

fn get_tmgr_and_vtable() -> Option<(*mut c_void, *const usize)> {
    let inst: TimeInstFn = unsafe {
        transmute(TIME_MANAGER_INSTANCE_ADDR)
    };

    let tmgr = inst();
    if tmgr.is_null() {
        hb_exception(ERROR_RTC_TMGR_ISNULL, 0x0);
        return None;
    }

    let vtable = unsafe {
        *(tmgr as *const *const usize)
    };

    Some((tmgr, vtable))
}

fn read_raw() -> Option<[u8; 16]> {
    let (tmgr, vtable) = get_tmgr_and_vtable()?;

    let get_addr = unsafe {
        *vtable.add(TIME_MANAGER_VTABLE_GET_TIME_OFFSET_INDEX)
    };

    let get: TimeGetFn = unsafe {
        transmute(get_addr)
    };

    let mut buf = [0u8; 16];
    get(buf.as_mut_ptr(), tmgr);

    Some(buf)
}

fn write_raw(seconds: u8, minutes: u8, hours: u8, day_of_month: u8, month: u8, year: u16) -> bool {
    let Some((tmgr, vtable)) = get_tmgr_and_vtable() else {
        return false;
    };

    let set_addr = unsafe {
        *vtable.add(TIME_MANAGER_VTABLE_SET_TIME_OFFSET_INDEX)
    };

    let set: TimeSetFn = unsafe {
        transmute(set_addr)
    };


    let mut buf = [0u8; 16];

    let y = year.to_le_bytes();
    buf[0] = y[0];
    buf[1] = y[1];
    buf[2] = month;
    buf[3] = day_of_month;
    buf[8] = hours;
    buf[9] = minutes;
    buf[10] = seconds;
    
    set(tmgr, buf.as_mut_ptr());
    return true;
}

/// Reads datetime from RTC
pub fn hb_rtc_read() -> Option<HbRtcTime> {
    let bytes = read_raw()?;

    Some(
        HbRtcTime { 
            seconds: bytes[0], 
            minutes: bytes[1], 
            hours: bytes[2], 
            day_of_month: bytes[3], 
            month: bytes[4], 
            year: u16::from_le_bytes([bytes[6], bytes[7]]), 
            weekday: bytes[0], 
        }
    )
}

/// Writes datetime on RTC
pub fn hb_rtc_write(year: u16, month: u8, day: u8, hour: u8, minute: u8, second: u8) -> bool {
    if !date_validation(year, month, day, hour, minute, second) {
        return false;
    }

    write_raw(second, minute, hour, day, month, year)
}