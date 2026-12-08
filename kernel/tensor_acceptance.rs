// SPDX-License-Identifier: CC0-1.0
use phoneai_kernel::tensor::*;
/// Only called after EL1 FP access and vector installation, before scheduler.
pub fn run() {
    let mut seed=0x1324abcd_u32;
    fn byte(seed:&mut u32)->u8 {
        *seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (*seed>>24) as u8
    }
    for i in 0..1024 {
        let mut a=core::array::from_fn(|_|byte(&mut seed) as i8);
        let mut b=core::array::from_fn(|_|byte(&mut seed) as i8);
        let packed=core::array::from_fn(|_|byte(&mut seed));
        if i==0 { a=[-128;32]; b=[-128;32]; }
        if i==1 { a=[-128;32]; b=[127;32]; }
        if unsafe{dot_i8_neon(&a,&b)}!=dot_i8(&a,&b) ||
            unsafe{dot_q4_q8_neon(&packed,&b)}!=dot_q4_q8(&packed,&b) {
            crate::fail("tensor parity");
        }
    }
    crate::field("TENSOR_PARITY_CASES=",2048);
    crate::print("TENSOR_NEON_PARITY_OK\n");
}
