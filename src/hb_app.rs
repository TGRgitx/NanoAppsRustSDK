// Module for some basic core app features
use crate::{HbShared ,hb_diag::{WARNING_APP_TOPSCREEN_ISNULL, hb_warn}};

mod ffi {
    use core::ffi::c_void;
    use crate::HbShared;

    unsafe extern "C" {
        pub static hb_shared: *mut HbShared;
        pub unsafe fn hb_silver_history_settled_top() -> *mut c_void;
        pub unsafe fn hb_silver_pop_top(p: *mut c_void, style: i32) -> i32;
    }
}

const HB_SILVER_POP_SLIDE: i32 = 0;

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

/// Quick access to [`HbShared`] structure for some
/// specific code.
pub fn hb_shared() -> Option<&'static HbShared> {
    let p = unsafe {
        ffi::hb_shared
    };
    unsafe {
        p.as_ref()
    }
}

#[allow(dead_code)]
fn hb_app_exit() -> bool {
    let top = unsafe {
        ffi::hb_silver_history_settled_top()
    };

    if top.is_null() {
        hb_warn(WARNING_APP_TOPSCREEN_ISNULL, 0x0);
        return false;
    }

    let result = unsafe {
        ffi::hb_silver_pop_top(top, HB_SILVER_POP_SLIDE)
    };

    result == 1
}