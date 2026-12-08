// SPDX-License-Identifier: CC0-1.0
//! Fixed QEMU virt/GICv2 BSP, never used for arbitrary mobile hardware.
use core::ptr;
pub const UART: usize = 0x0900_0000;
pub const DTB: usize = 0x4000_0000;
pub const GICD: usize = 0x0800_0000;
pub const GICC: usize = 0x0801_0000;
pub const TIMER_IRQ: u32 = 30;
fn read(base: usize, offset: usize) -> u32 {
    unsafe { ptr::read_volatile((base + offset) as *const u32) }
}
fn write(base: usize, offset: usize, value: u32) {
    unsafe { ptr::write_volatile((base + offset) as *mut u32, value); }
}
pub fn gic_init() {
    write(GICC, 0, 0);
    write(GICD, 0, 0);
    write(GICD, 0x180, 0xffff_0000); // disable PPIs
    write(GICD, 0x280, 1 << TIMER_IRQ);
    unsafe { ptr::write_volatile((GICD + 0x400 + TIMER_IRQ as usize) as *mut u8, 0x80); }
    write(GICC, 4, 0xff);
    write(GICC, 8, 0);
    write(GICD, 0x100, 1 << TIMER_IRQ);
    write(GICD, 0, 1);
    write(GICC, 0, 1);
    crate::arch::barrier();
}
pub fn acknowledge() -> u32 { read(GICC, 0x0c) }
pub fn end(token: u32) {
    crate::arch::barrier();
    write(GICC, 0x10, token);
    crate::arch::barrier();
}
pub fn gic_stop() {
    write(GICD, 0x180, 1 << TIMER_IRQ);
    crate::arch::barrier();
}
