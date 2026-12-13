#![no_std]
use sdk_rust::{HbSpoint, hb_touch_mb::{hb_touch_snap_read}, hb_raw_surface::{hb_raw_fill, hb_raw_disc}};

const COLORS: [u32; 8] = [
    0x00E63946, // Coral red
    0x00F4A261, // Sandy orange
    0x00E9C46A, // Mustard yellow
    0x002A9D8F, // Teal
    0x00264653, // Dark slate blue
    0x00457B9D, // Steel blue
    0x009B5DE5, // Purple
    0x00F15BB5, // Bright pink
];

fn init(_w: i32, _h: i32) {}

fn frame(_t: &HbSpoint) {
    hb_raw_fill(0x000000);

    for(q, f) in hb_touch_snap_read().fingers().iter().enumerate() {
        if f.active {
            hb_raw_disc(f.x, f.y, 20, COLORS[q]);
        }
    }
}

sdk_rust::hb_raw_app!(init, frame);

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop {}
}