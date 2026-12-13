#![no_std]

use core::{ffi::c_void, sync::atomic::{AtomicU32, AtomicI32}};

pub mod hb_heap;
pub mod hb_raw_surface;
pub mod hb_trace;
pub mod hb_touch_mb;

pub use hb_trace::hb_trace_log;


pub const HB_SHARED_MAGIC: u32 = 0x48534248; // 'HBSH'
pub const HB_SHARED_VERSION: u32 = 2;

mod ffi {
    use super::HbShared;
    unsafe extern "C" {
        pub static hb_shared: *mut HbShared;
    }
}

#[repr(C)]
pub struct HbSpoint {
    pub x: i16,
    pub y: i16,
    pub down: i32,
}

#[repr(C)]
pub struct HbTouchSnap {
    pub magic: AtomicU32,
    pub seq: AtomicU32,
    pub finger: [[AtomicI32; 4]; 8],
}

#[repr(C)]
pub struct HbShared {
    pub magic: u32,
    pub version: u32,
    pub touch: [AtomicI32; 4],
    pub aux_block: *mut c_void,
    pub screenshot_mode: u8,
    pub statusbar_demo: u8,
    pub pad: [u8; 2],
    pub trace: Option<unsafe extern "C" fn(*const u8, u32, u32)>,
    pub prepare_unload: Option<unsafe extern "C" fn() -> i32>,
    pub touch_snap: HbTouchSnap,
    pub preboot: [u32; 4],
    pub statusicon: [u32; 2],
}

#[macro_export]
macro_rules! hb_raw_app {
    ($init:path, $frame:path) => {
        #[unsafe(no_mangle)] 
        pub extern "C" fn hb_raw_init(w: i32, h: i32) {
            $init(w, h)
        }
        #[unsafe(no_mangle)] 
        pub extern "C" fn hb_raw_frame(t: &$crate::HbSpoint) {
            $frame(t)
        }
    };
}

pub fn hb_shared() -> Option<&'static HbShared> {
    let p = unsafe {
        ffi::hb_shared
    };
    unsafe {
        p.as_ref()
    }
}