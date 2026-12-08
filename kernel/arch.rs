// SPDX-License-Identifier: CC0-1.0
use core::arch::asm;

#[repr(C)]
pub struct Frame {
    pub regs: [u64; 31],
    pub elr: u64,
    pub spsr: u64,
    pub pad: u64,
}
const _: () = assert!(core::mem::size_of::<Frame>() == 272);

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
