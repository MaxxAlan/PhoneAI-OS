// SPDX-License-Identifier: CC0-1.0
//! Integer tensor primitives. No allocator, floating-point runtime or model dependency.
pub const BLOCK: usize = 32;
pub type Q8 = [i8; BLOCK];
/// Offset-binary nibble codes: low nibbles are elements 0–15,
/// high nibbles are elements 16–31, zero point 8. Scale is external.
pub type Q4 = [u8; BLOCK / 2];

pub fn dot_i8(a: &Q8, b: &Q8) -> i32 {
    a.iter().zip(b).map(|(&x, &y)| i32::from(x) * i32::from(y)).sum()
}
pub fn unpack_q4(packed: &Q4) -> Q8 {
    let mut a = [0i8; BLOCK];
    for (i, &x) in packed.iter().enumerate() {
        a[i] = (x & 15) as i8 - 8;
        a[i + 16] = (x >> 4) as i8 - 8;
    }
    a
}
pub fn dot_q4_q8(a: &Q4, b: &Q8) -> i32 {
    dot_i8(&unpack_q4(a), b)
}

#[cfg(all(target_arch = "aarch64", target_os = "none"))]
core::arch::global_asm!(include_str!("../arch/aarch64/tensor.S"));
#[cfg(all(target_arch = "aarch64", target_os = "none"))]
extern "C" {
    fn phoneai_dot_i8x32_neon(a: *const i8, b: *const i8) -> i32;
}
/// # Safety
/// Caller must establish EL1 FP/Advanced SIMD access and preserve FP/SIMD
/// context on every asynchronous and synchronous exception on this CPU.
/// Do not call from EL0 or on an unsupported CPU.
#[cfg(all(target_arch = "aarch64", target_os = "none"))]
pub unsafe fn dot_i8_neon(a: &Q8, b: &Q8) -> i32 {
    phoneai_dot_i8x32_neon(a.as_ptr(), b.as_ptr())
}
/// # Safety
/// Same requirements as dot_i8_neon.
#[cfg(all(target_arch = "aarch64", target_os = "none"))]
pub unsafe fn dot_q4_q8_neon(a: &Q4, b: &Q8) -> i32 {
    dot_i8_neon(&unpack_q4(a), b)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn extremes() {
        assert_eq!(dot_i8(&[-128;32], &[-128;32]), 524288);
        assert_eq!(dot_i8(&[-128;32], &[127;32]), -520192);
        assert_eq!(dot_i8(&[0;32], &[127;32]), 0);
    }
    #[test] fn nibble_order() {
        let x = unpack_q4(&[0xf0;16]);
        assert_eq!(&x[..16], &[-8;16]);
        assert_eq!(&x[16..], &[7;16]);
        assert_eq!(dot_q4_q8(&[0x88;16], &[127;32]), 0);
    }
    #[test] fn signed_q4() {
        assert_eq!(dot_q4_q8(&[0;16], &[-128;32]), 32768);
        assert_eq!(dot_q4_q8(&[255;16], &[-128;32]), -28672);
    }
}
