use core::sync::atomic::{AtomicI32, Ordering};

const ACCEL_SAMPLE_GLOBAL: u32 = 0x08a91e50;

pub fn hb_accel_read_raw() -> [i32; 3] {
    let p = unsafe { 
        &*(ACCEL_SAMPLE_GLOBAL as *const [AtomicI32; 3])
    };

    [
        p[0].load(Ordering::Relaxed),
        p[1].load(Ordering::Relaxed),
        p[2].load(Ordering::Relaxed),
    ]
}

pub fn hb_accel_read_milli_g() -> [i32; 3] {
    let raw = hb_accel_read_raw();
    let out = [
        ((raw[0] as i64 * 1000) >> 16) as i32,
        ((raw[1] as i64 * 1000) >> 16) as i32,
        ((raw[2] as i64 * 1000) >> 16) as i32,
    ];

    out
}