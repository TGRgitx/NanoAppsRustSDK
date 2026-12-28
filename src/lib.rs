//! NanoApps Rust SDK root
//! 
//! Here are some structures, macros and
//! functions for quick access to some parts
//! of the SDK

#![no_std]

use core::{ffi::c_void, sync::atomic::{AtomicU32, AtomicI32}};

mod hb_diag;

pub mod hb_accel;
pub mod hb_font;
pub mod hb_hash;
pub mod hb_heap;
pub mod hb_raw_surface;
pub mod hb_rtc;
pub mod hb_text;
pub mod hb_touch_mb;
pub mod hb_trace;

pub use hb_trace::hb_trace_log;

/// Magic of hb_shared
pub const HB_SHARED_MAGIC: u32 = 0x48534248; // 'HBSH'
/// Version of hb_shared
pub const HB_SHARED_VERSION: u32 = 2;

mod ffi {
    use super::HbShared;
    unsafe extern "C" {
        pub static hb_shared: *mut HbShared;
    }
}
/// "Point of contact" with touchscreen in resident
#[repr(C)]
pub struct HbSpoint {
    pub x: i16,
    pub y: i16,
    pub down: i32,
}

/// "Point of contact" with multitouch workarounds
/// in our code (see hb_touch_mb.rs)
#[repr(C)]
pub struct HbTouchSnap {
    pub magic: AtomicU32,
    pub seq: AtomicU32,
    pub finger: [[AtomicI32; 4]; 8],
}

/// shared block with resident
#[repr(C)]
pub struct HbShared {
    /// HB_SHARED_MAGIC
    pub magic: u32,
    /// HB_SHARED_VERSION
    pub version: u32,
    /// Resident-latched touch mailbox [magic, x, y, pressed] (see hb_touch_mb.rs)
    pub touch: [AtomicI32; 4],
    /// One app-owned hb_os_alloc block the resident frees on unload (see hb_heap.rs)
    pub aux_block: *mut c_void,
    pub screenshot_mode: u8,
    pub statusbar_demo: u8,
    pub pad: [u8; 2],
    /// The resident's trace ring logger (hb_trace_log forwards here), but we aren't using it for compatibility
    /// with C SDK.
    pub trace: Option<unsafe extern "C" fn(*const u8, u32, u32)>,
    pub prepare_unload: Option<unsafe extern "C" fn() -> i32>,
   /// Multi-finger snapshot(see hb_touch_mb.rs)
    pub touch_snap: HbTouchSnap,
    pub preboot: [u32; 4],
    pub statusicon: [u32; 2],
    pub bt: [u32; 2],
    pub net: [u32; 2],
}

/// Macro for creating cycle of raw app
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

/// Quick access to HbShared structure for some
/// specific code.
pub fn hb_shared() -> Option<&'static HbShared> {
    let p = unsafe {
        ffi::hb_shared
    };
    unsafe {
        p.as_ref()
    }
}

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    let loc = _info.location();
    match loc {
        Some(loc) => {
            hb_trace_log!("APPCRASH", loc.line(), loc.column());
            hb_trace_log!("APPFILE", crate::hb_hash::fnv1a32(loc.file().as_bytes()), 0x0)
        },
        None => hb_trace_log!("APPCRASH", 0x0, 0x0),
    }
    loop {}
}