#![no_std]
use core::sync::atomic::{Ordering, AtomicU32};
use sdk_rust::{hb_trace_log, HbSpoint, hb_touch_mb::{hb_touch_snap_read}, hb_accel::hb_accel_read_milli_g, hb_raw_surface::{hb_raw_fill, hb_raw_fill_rect, hb_raw_disc}};

static FRAMES: AtomicU32 = AtomicU32::new(0);

fn init(_w: i32, _h: i32) {}

fn frame(_t: &HbSpoint) {
    hb_raw_fill(0x000000);
    let [ax, ay, az] = hb_accel_read_milli_g();
    let r = 12;
    let bx = (120 + ax * 120 / 1000).clamp(r, 240 - r);
    let by = (216 + ay * 216 / 1000).clamp(r, 432 - r);

    bar(10, ax, 0x00FF4040);
    bar(22, ay, 0x0040FF40);
    bar(34, az, 0x004040FF);
    
    hb_raw_disc(bx, by, 20, 0x00F4A261);

    let n = FRAMES.load(Ordering::Relaxed);
    FRAMES.store(n + 1, Ordering::Relaxed);
    if n % 60 == 0 {
        hb_trace_log!("ACCEL", ax as u32, ay as u32);
    }
}

sdk_rust::hb_raw_app!(init, frame);

fn bar(y: i32, v: i32, color: u32) {
    let len = v.abs() * 100 / 1000;
    let x0 = if v >= 0 {
        120
    } else {
        120 - len
    };
    hb_raw_fill_rect(x0, y, len, 8, color);
}

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop {}
}