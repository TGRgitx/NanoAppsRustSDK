//! Read battery state from the OS PMU cache.
//!
//! The convenience helper below treats the low-rate and normal 
//! charging states as "charging".

use core::{mem::transmute, sync::atomic::{AtomicU32, Ordering}};

use crate::hb_diag::{WARNING_BATTERY_UNDEFINED_STATE, hb_warn};

const POWER_MANAGER_BATTERY_VOLTAGE_ADDR: usize = 0x080109ac | 1;
const BATTERY_CACHE_BASE: usize = 0x0890c070;
const OFF_CACHED_CHARGE_STATE: usize = 0x00;
// const OFF_CACHED_VOLTAGE: usize = 0x08;  this constant is never used
const OFF_CACHED_LEVEL: usize = 0x0c;

type BatteryVoltageFn = unsafe extern "C" fn(out_mv: *mut u32);

/// Enum for easy state managing 
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BatteryState {
    Undefined,
    NotCharging,
    Charged,
    Charging
}

fn charge_state_match(state: u32) -> BatteryState {
    match state {
        1 => BatteryState::NotCharging,
        4 => BatteryState::Charged,
        5 | 6 => BatteryState::Charging,
        _ => {
            hb_warn(WARNING_BATTERY_UNDEFINED_STATE, state);
            BatteryState::Undefined
        }
    }
}

fn get_battery_charger_state() -> u32 {
    let p = (BATTERY_CACHE_BASE + OFF_CACHED_CHARGE_STATE) as *const AtomicU32;
    unsafe {
        (*p).load(Ordering::Relaxed)
    }
}

/// Returns battery voltage in milli-volts
/// 
/// Use the OS wrapper rather than direct memread - slight extra
/// safety since the function reads the cache under whatever lock 
/// the PMU code holds.
pub fn hb_battery_voltage_mv() -> u32 {
    let mut mv: u32 = 0;
    unsafe {
        let get_voltage: BatteryVoltageFn = transmute(POWER_MANAGER_BATTERY_VOLTAGE_ADDR);
        get_voltage(&mut mv as *mut u32);
    };

    mv
}

/// Returns battery level from 0 to 15
pub fn hb_battery_level_0_to_15() -> u32 {
    let p = (BATTERY_CACHE_BASE + OFF_CACHED_LEVEL) as *const AtomicU32;
    unsafe {
        (*p).load(Ordering::Relaxed)
    }
}

/// Returns one of the current states of battery
/// 
/// (if meaning of value is Undefined it also warns in trace about it
/// and you can see it there as second value after 0x00080001)
pub fn hb_battery_charger_state() -> BatteryState {
    charge_state_match(get_battery_charger_state())
}

/// Returns charging state in simplified variant(Charging = true, Not Charging = false)
pub fn hb_battery_is_charging() -> bool {   
    matches!(hb_battery_charger_state(), BatteryState::Charging)
}
