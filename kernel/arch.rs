// SPDX-License-Identifier: CC0-1.0
use core::arch::asm;

#[repr(C, align(16))]
pub struct Frame {
    pub regs: [u64; 31],
    pub elr: u64,
    pub spsr: u64,
    pub pad: u64,
    pub q: [[u64; 2]; 32],
    pub fpcr: u64,
    pub fpsr: u64,
}
const _: () = {
    assert!(core::mem::size_of::<Frame>() == 800);
    assert!(core::mem::align_of::<Frame>() == 16);
    assert!(core::mem::offset_of!(Frame, elr) == 248);
    assert!(core::mem::offset_of!(Frame, spsr) == 256);
    assert!(core::mem::offset_of!(Frame, q) == 272);
    assert!(core::mem::offset_of!(Frame, fpcr) == 784);
    assert!(core::mem::offset_of!(Frame, fpsr) == 792);
};

/// This EL1-only prototype requires base Arm FP and Advanced SIMD.
/// Rust remains softfloat; explicit assembly owns the vector register state.
pub fn init_fpsimd() -> bool {
    let features: u64;
    let mut cpacr: u64;
    unsafe {
        asm!("mrs {}, id_aa64pfr0_el1", out(reg) features, options(nomem, nostack));
        if (features >> 16) & 15 == 15 || (features >> 20) & 15 == 15 {
            return false;
        }
        asm!("mrs {}, cpacr_el1", out(reg) cpacr, options(nomem, nostack));
        // FPEN=01: EL1 permitted, EL0 still trapped.
        cpacr = (cpacr & !(3 << 20)) | (1 << 20);
        asm!("msr cpacr_el1, {}", "isb", in(reg) cpacr, options(nostack));
        asm!("mrs {}, cpacr_el1", out(reg) cpacr, options(nomem, nostack));
        if (cpacr >> 20) & 3 != 1 { return false; }
        asm!("msr fpcr, xzr", "msr fpsr, xzr", options(nostack));
    }
    true
}

pub fn barrier() {
    unsafe { asm!("dsb sy", "isb", options(nostack)); }
}
pub fn counter() -> u64 {
    let n: u64;
    unsafe { asm!("isb", "mrs {}, cntpct_el0", out(reg) n, options(nostack)); }
    n
}
pub fn frequency() -> u64 {
    let n: u64;
    unsafe { asm!("mrs {}, cntfrq_el0", out(reg) n, options(nomem, nostack)); }
    n
}
pub fn timer_deadline(n: u64) {
    unsafe { asm!("msr cntp_cval_el0, {}", "msr cntp_ctl_el0, {}", "isb",
        in(reg) n, in(reg) 1u64, options(nostack)); }
}
pub fn timer_stop() {
    unsafe { asm!("msr cntp_ctl_el0, {}", "isb", in(reg) 0u64, options(nostack)); }
}
pub fn irq_enable() { unsafe { asm!("msr daifclr, #2", "isb", options(nostack)); } }
pub fn irq_disable() { unsafe { asm!("msr daifset, #2", "isb", options(nostack)); } }
