//! hb_raw_surface.rs - Raw Surface basics for raw apps
//! 
//! Direct-draw Silver surface runtime
//! 
//! Build: RAW_SURFACE := 1 in the app Makefile (HBAppKind 1 — same view as an
//! LVGL surface). The framebuffer is XRGB8888, row-major.
mod ffi {
    unsafe extern "C" {
        pub safe fn hb_raw_fb() -> *mut u32;
        pub safe fn hb_raw_w() -> i32;
        pub safe fn hb_raw_h() -> i32;
    }
}

/// Representing Surface as a structure
pub struct Surface {
    fb: &'static mut [u32],
    w: i32,
    h: i32,
}

impl Surface {
    fn get() -> Option<Surface>{
        let ptr = ffi::hb_raw_fb();
        let w = ffi::hb_raw_w();
        let h = ffi::hb_raw_h();
        if ptr.is_null() || w <= 0 || h <= 0 {
            return None;
        }
        let fb = unsafe {
            core::slice::from_raw_parts_mut(ptr, (w * h) as usize) 
        };
        Some(Surface {
            fb,
            w,
            h
        })

    }

}

/// Draws a rectangle
/// hb_raw_fill_rect(x, y, width, height, color in XRGB888)
pub fn hb_raw_fill_rect(mut x: i32, mut y: i32, mut w: i32, mut h: i32, mut rgb: u32) {
    let Some(surf) = Surface::get() else {
        return;
    };

    rgb |= 0xff000000;

    if x < 0 { 
        w += x; 
        x = 0; 
    }
    if y < 0 { 
        h += y; 
        y = 0; 
    }
    if x.saturating_add(w) > surf.w { 
        w = surf.w - x; 
    }
    if y.saturating_add(h)> surf.h { 
        h = surf.h - y; 
    }
    if w <= 0 || h <= 0 { 
        return; 
    }

    let (x, y, w, h, stride) = (x as usize, y as usize, w as usize, h as usize, surf.w as usize);

    for yy in 0..h {
        let start = (y + yy) * stride + x;
        surf.fb[start..start + w].fill(rgb);
    }

}

/// Fills all screen with color in XRGB888
pub fn hb_raw_fill(rgb: u32) {
    hb_raw_fill_rect(0, 0, ffi::hb_raw_w(), ffi::hb_raw_h(), rgb);
}

/// Draws rectangle ouline 
pub fn hb_raw_rect_outline(x: i32, y: i32, w: i32, h: i32, t: i32, rgb: u32) {
    if t <= 0 {
        return;
    }

    hb_raw_fill_rect(x, y, w, t, rgb);
    hb_raw_fill_rect(x, y + h - t, w, t, rgb);
    hb_raw_fill_rect(x, y, t, h, rgb);
    hb_raw_fill_rect(x + w - t, y, t, h, rgb);
}

/// Draws a circle
pub fn hb_raw_disc(cx: i32, cy: i32, mut r: i32, mut rgb: u32) {
    let Some(surf) = Surface::get() else {
        return;
    };

    rgb |= 0xff000000;
    if r < 1 {
        r = 1;
    }

    for dy in -r..=r {
        let y = cy + dy;
        if y < 0 || y >= surf.h {
            continue;
        }
        for dx in -r..=r {
            let x = cx + dx;
            if x < 0 || x >= surf.w {
                continue;
            }
            if dx * dx + dy * dy > r * r { 
                continue;
            }
            surf.fb[(y as isize * surf.w as isize + x as isize) as usize] = rgb;
        }
    }
}

/// Copies picture from the buffer
pub fn hb_raw_blit(mut x: i32, mut y: i32, mut w: i32, mut h: i32, src: &[u32]) {
    let Some(surf) = Surface::get() else {
        return;
    };

    let mut sx0 = 0;
    let mut sy0 = 0;
    let sw = w;
    if x < 0 {
        sx0 = -x;
        w += x;
        x = 0;
    }

    if y < 0 {
        sy0 = -y;
        h += y;
        y = 0;
    }

    if x.saturating_add(w) > surf.w {
        w = surf.w - x;
    }

    if y.saturating_add(h) > surf.h {
        h = surf.h - y;
    }

    if w <= 0 || h <= 0 {
        return;
    }

    match (w as usize).checked_mul(h as usize) {
        Some(n) if src.len() >= n => {}
        _ => return,
    }

    for yy in 0..h {
        let offset = ((y + yy) as isize * surf.w as isize + x as isize) as usize;
        let d = &mut surf.fb[offset..offset + w as usize];
        let src_offset = ((sy0 + yy) as isize * sw as isize + sx0 as isize) as usize;
        let s = &src[src_offset..src_offset + w as usize];

        for (dst, &px) in d.iter_mut().zip(s) {
            *dst = px | 0xff000000;
        }
    }

}