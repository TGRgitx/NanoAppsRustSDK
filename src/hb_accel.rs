//! hb_accel.rs — read 3-axis accelerometer samples.
//! The OS runs a high-priority accelerometer task that polls the
//! hardware and stores each sample into a global accel struct at
//! 0x08a91e50 (3 × int32_t = X, Y, Z raw). The scale factor
//! 1/65536 ≈ 1.52588e-5 converts raw counts to g-units.

use core::sync::atomic::{AtomicI32, Ordering};

const ACCEL_SAMPLE_GLOBAL: u32 = 0x08a91e50;

/// Just reads raw data about accelerometer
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


/// Scaled to milli-g (1g = 1000). Avoids float math but stays human-
/// readable: stationary device flat-on-back reads roughly z=+1000.
///
/// Conversion: raw * (1000 / 65536). Implemented as
/// `(raw * 1000) >> 16` which keeps full int32 precision and avoids
/// any floating-point ops.
pub fn hb_accel_read_milli_g() -> [i32; 3] {
    let raw = hb_accel_read_raw();
    let out = [
        ((raw[0] as i64 * 1000) >> 16) as i32,
        ((raw[1] as i64 * 1000) >> 16) as i32,
        ((raw[2] as i64 * 1000) >> 16) as i32,
    ];

    out
}