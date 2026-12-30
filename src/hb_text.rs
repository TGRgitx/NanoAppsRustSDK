//! Text/Digit rendering using a built-in 8x8 bitmap font.
//!
//! Uses `hb_font` for drawing like a char
//! instead of C SDK direct MIPI drawing
//!
//! Digit rendering is atomic per glyph (set window + 8 strips). The OS
//! sync-screen timer may still preempt between strips on screens with
//! active redraw — keep glyph count small or accept some racing.

use crate::{hb_diag::{WARNING_DRAW_DIGIT_DIGIT_MORE_THAN_15, WARNING_DRAW_UINT_NDIGITS_EQ_0, WARNING_DRAW_UINT_NDIGITS_MORE_THAN_10, hb_warn}, hb_font::hb_raw_draw_char};

const HB_TEXT_SCALE: u8 = 4;

fn draw_hex(x: i32, y: i32, v: u32, n_digits: u8, fg: u32, bg: u32) {
    let nw = i32::from(8 * HB_TEXT_SCALE);
    let mut v = v;

    for i in (0..n_digits).rev() {
        let sym = (v & 0xF) as u8;
        hb_raw_draw_digit(x + i32::from(i) * nw, y, sym, fg, bg);
        v >>= 4;
    }
}

/// Renders hex digit
pub fn hb_raw_draw_digit(x: i32, y: i32, digit: u8, fg: u32, bg: u32) {
    let d = if digit > 15 {
        hb_warn(WARNING_DRAW_DIGIT_DIGIT_MORE_THAN_15, u32::from(digit));
        0
    } else {
        digit
    };

    let c = b"0123456789ABCDEF"[usize::from(d)] as char;

    hb_raw_draw_char(x, y, c, HB_TEXT_SCALE, fg, bg);
}

/// Renders u32 digits
pub fn hb_raw_draw_uint(x: i32, y: i32, n: u32, n_digits: u8, fg: u32, bg: u32) {
    if n_digits == 0 {
        hb_warn(WARNING_DRAW_UINT_NDIGITS_EQ_0, n);
        return;
    }

    let nd = if n_digits > 10 {
        hb_warn(WARNING_DRAW_UINT_NDIGITS_MORE_THAN_10, u32::from(n_digits));
        10
    } else {
        n_digits
    };

    let nw = i32::from(8 * HB_TEXT_SCALE);
    let mut n = n;

    for i in (0..nd).rev() {
        let num = (n % 10) as u8;
        hb_raw_draw_digit(x + i32::from(i) * nw, y, num, fg, bg);
        n /= 10;
    }
}

/// Render 16-bit hex value as 4 hex chars. Fits 240px screen.
pub fn hb_raw_draw_hex16(x: i32, y: i32, v: u16, fg: u32, bg: u32) {
    draw_hex(x, y, u32::from(v), 4, fg, bg);
}

/// Render a 32-bit hex value as 8 hex characters (no '0x' prefix).
/// 
/// Uses `HB_DIGIT_W` per character — total width = 8 * `HB_DIGIT_W`.
pub fn hb_raw_draw_hex32(x: i32, y: i32, v: u32, fg: u32, bg: u32) {
    draw_hex(x, y, v, 8, fg, bg);
}