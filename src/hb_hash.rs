//! hb_hash.rs - my own hash functions module
//! 
//! I created it 'cause orig C SDK don't have one
//! This might be helpful for other devs
//! who don't want to impl some hash
//! functions for some operations
//! (if of course I add... more of these... functions)

const FNV1A32_OFFSET_BASIS: u32 = 0x811C9DC5;
const FNV1A32_FNV_PRIME: u32 = 0x01000193;

const fn fnv1a32_update(current: u32, data: &[u8]) -> u32 {
    let mut c = current;
    let mut i = 0;

    while i < data.len() {
        let d = data[i] as u32;
        c ^= d;
        c = c.wrapping_mul(FNV1A32_FNV_PRIME);

        i += 1;
    }

    c
}

/// FNV-1A 32 bit variant hash function
/// 
/// Used for APPCRASH and APPFILE markers and you
/// can use it for smth else
pub const fn fnv1a32(data: &[u8]) -> u32 {
    let hash = fnv1a32_update(FNV1A32_OFFSET_BASIS, data);

    hash
}