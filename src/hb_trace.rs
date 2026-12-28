//! hb_trace.rs - breadcrumb ring that survives a panic reboot.

mod ffi {
    use core::ffi::c_char;
    unsafe extern "C" {
        pub fn hb_trace_log(tag: *const c_char, v1: u32, v2: u32);
    }
}

/// macro hb_trace_log!(&Tag, v1, v2);
/// for logging into standard system of tracing
#[macro_export]
macro_rules! hb_trace_log {
    ($tag:literal, $a:expr, $b:expr) => {{
        const T: $crate::hb_trace::Tag = $crate::hb_trace::Tag::__new($tag);
        $crate::hb_trace::hb_trace_log(&T, $a, $b)
    }};
}

/// Specific array-like struct for some checks
/// To be simple: this is just &str, but with some checks
pub struct Tag([u8; 9]);

impl Tag {
    #[doc(hidden)]
    pub const fn __new(s: &str) -> Tag {
        let b = s.as_bytes();
        assert!(b.len() <= 8, "Tag can't be longer than 8 characters");
        let mut out = [0u8; 9];
        let mut i = 0;
        while i < b.len() {
            assert!(b[i].is_ascii(), "Tag can't contain non-ASCII symbols");
            out[i] = b[i];
            i += 1;
        }
        Tag(out)
    }
}


pub fn hb_trace_log(tag: &Tag, v1: u32, v2: u32) {
    unsafe {
        ffi::hb_trace_log(tag.0.as_ptr().cast(), v1, v2)
    }
}