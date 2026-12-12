#![no_std]

pub mod hb_heap;
pub mod hb_raw_surface;
pub mod hb_trace;

pub use hb_trace::hb_trace_log;

pub const HB_SHARED_MAGIC: u32 = 0x48534248; // 'HBSH'
pub const HB_SHARED_VERSION: u32 = 2;

#[repr(C)]
pub struct HbSpoint {
    pub x: i16,
    pub y: i16,
    pub down: i32,
}

#[repr(C)]
pub struct HbShared {
    pub magic: u32,
    pub version: u32,
    pub touch: [i32; 4],
    pub aux_block: *mut core::ffi::c_void,
    pub screenshot_mode: u8,
    pub statusbar_demo: u8,
    pub pad: [u8; 2],
    pub trace: Option<unsafe extern "C" fn(*const u8, u32, u32)>,
    pub prepare_unload: Option<unsafe extern "C" fn() -> i32>,
    pub touch_snap: [u32; 34],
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
