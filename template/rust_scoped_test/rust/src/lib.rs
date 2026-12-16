#![no_std]
use sdk_rust::{HbSpoint, hb_raw_surface::{hb_raw_fill}, hb_trace_log, hb_heap::{Heap, Scoped}};

fn init(_w: i32, _h: i32) {
    let heap = Heap::new();
    let a = heap.free_bytes();
    {
        let Some(mut t) = Scoped::new(&heap, 32768) 
        else {
            return;    
        };
        let s = t.as_mut_slice();
        for i in 0..s.len() {
            s[i] = (i as u8) ^ 0x5A;
        }
            
        let mut ok = true;
        for i in 0..s.len() {
            if s[i] != (i as u8) ^ 0x5A {
                ok = false;
            }
        }

        let b = heap.free_bytes();
        hb_raw_fill(
            if ok {
                0x0000FF00
            } else {
                0x00FF0000
            }
            );
        hb_trace_log!("SC_IN", b, 32768);
    }

    let c = heap.free_bytes();
    hb_trace_log!("SC_OUT", a, c);
}

fn frame(_t: &HbSpoint) {}

sdk_rust::hb_raw_app!(init, frame);

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop {}
}