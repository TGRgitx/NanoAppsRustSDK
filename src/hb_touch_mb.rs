use core::sync::atomic::Ordering;

use crate::{HbShared, hb_shared};

const HB_TOUCH_MB_MAGIC: u32 = 0x54504e54;
const HB_TOUCH_SNAP_MAGIC: u32 = 0x504e5354;
const SNAP_EMPTY: i32 = 0xff;

pub enum TouchMb {
    Unavailable,
    Up {x: i32, y: i32},
    Down {x: i32, y: i32},
}

impl TouchMb {
    pub fn pos(&self) -> Option<(i32, i32)> {
        match *self {
            TouchMb::Down { 
                x,
                y,
            } => Some((x, y)),
            TouchMb::Up { 
                x,
                y,
            } => Some((x, y)),
            _ => None,
        }
    }
    pub fn is_available(&self) -> bool {
        !matches!(self, TouchMb::Unavailable)
    }
}

pub enum Touch {
    Unavailable,
    Idle,
    Fingers([Finger; 8]),
}

impl Touch {
    pub fn fingers(&self) -> &[Finger] {
        match self {
            Touch::Fingers(fs) => fs,
            _ => &[]
        }
    }
    pub fn is_available(&self) -> bool {
        !matches!(self, Touch::Unavailable)
    }
}

#[repr(C)]
pub struct HbTouchState {
    pub down: bool,
    pub x: i32,
    pub y: i32,
}

#[derive(Clone, Copy)]
pub struct Finger {
    pub active: bool,
    pub id: i32,
    pub status: i32,
    pub x: i32,
    pub y: i32,
}

impl Finger {
    pub const EMPTY: Finger = Finger {
        active: false,
        id: 0,
        status: 0,
        x: 0,
        y: 0,
    };
}

fn read_mailbox(shared: &HbShared) -> Option<HbTouchState> {
    let magic = shared.touch[0].load(Ordering::Relaxed);
    if magic as u32 != HB_TOUCH_MB_MAGIC {
        return None;
    }
    Some(HbTouchState { 
        down: shared.touch[3].load(Ordering::Relaxed) != 0, 
        x: shared.touch[1].load(Ordering::Relaxed), 
        y: shared.touch[2].load(Ordering::Relaxed),
    })
}

fn read_snap(shared: &HbShared) ->  Option<[Finger; 8]> {
    let snap = &shared.touch_snap;
    if snap.magic.load(Ordering::Relaxed) != HB_TOUCH_SNAP_MAGIC {
        return None;
    }

    let mut out = [Finger::EMPTY; 8];
    for q in 0..8 {
        let f = &snap.finger[q];
        let status = f[1].load(Ordering::Relaxed);
        if status == SNAP_EMPTY {
            continue;
        }
        out[q] = Finger { 
            active: true, 
            id: f[0].load(Ordering::Relaxed),
            status, 
            x: f[2].load(Ordering::Relaxed), 
            y: f[3].load(Ordering::Relaxed), 
        }
    }
    Some(out)
}

pub fn hb_touch_mb_read() -> TouchMb {
    match hb_shared().and_then(read_mailbox) {
        None => TouchMb::Unavailable,
        Some(t) if t.down => TouchMb::Down {
            x: t.x,
            y: t.y,
        },
        Some(t) => TouchMb::Up { 
            x: t.x, 
            y: t.y, 
        }
    }
}

pub fn hb_touch_snap_read() -> Touch {
    match hb_shared().and_then(read_snap) {
        None => Touch::Unavailable,
        Some(fs) if fs.iter().any(|f| f.active) => Touch::Fingers(fs),
        Some(_) => Touch::Idle,
    }
}