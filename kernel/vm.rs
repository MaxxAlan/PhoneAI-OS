// SPDX-License-Identifier: CC0-1.0
//! Initial EL1 address space: 39-bit VA, 4 KiB granule, QEMU virt only.
use core::{arch::asm, ptr};
use phoneai_kernel::memory::{PagePool, Range, PAGE};
const BLOCK: u64 = 2 * 1024 * 1024;
pub const ALIAS: u64 = 0x8000_0000;
const AF: u64 = 1 << 10;
const SH: u64 = 3 << 8;
const RO: u64 = 1 << 7;
const PXN: u64 = 1 << 53;
const UXN: u64 = 1 << 54;
const NORMAL: u64 = AF | SH | UXN;
const DATA: u64 = NORMAL | PXN;
const DEVICE: u64 = AF | PXN | UXN | (1 << 2);
#[repr(C, align(4096))]
struct Table([u64; 512]);
impl Table { const ZERO: Self = Self([0; 512]); }
static mut ROOT: Table = Table::ZERO;
static mut LOW: Table = Table::ZERO;
static mut RAM: Table = Table::ZERO;
static mut IMAGE: Table = Table::ZERO;
static mut ALIAS_L2: Table = Table::ZERO;
static mut ALIAS_L3: Table = Table::ZERO;
extern "C" {
    static __text_start: u8; static __text_end: u8;
    static __rodata_start: u8; static __rodata_end: u8;
    fn probe_read(addr: u64);
    fn probe_write(addr: u64, value: u64);
    pub static probe_read_fault: u8;
    pub static probe_write_fault: u8;
}
static mut EXPECT: u64 = 0;
static mut FAULTS: u64 = 0;
fn set(t: *mut Table, i: usize, val: u64) {
    assert!(i < 512);
    unsafe { ptr::write_volatile(t.cast::<u64>().add(i), val); }
}
fn table(t: *mut Table) -> u64 { t as u64 | 3 }
fn l2(addr: u64) -> usize { ((addr >> 21) & 511) as usize }
fn tlb_flush() {
    unsafe { asm!("dsb ishst", "tlbi vmalle1", "dsb ish", "isb", options(nostack)); }
}
pub fn enable(ram: Range, image: Range) {
    if ram.start != 0x4000_0000 || ram.end > 0x6000_0000 || ram.end % BLOCK != 0
        || image.start != 0x4020_0000 || image.end > image.start + BLOCK {
        crate::fail("MMU board limits");
    }
    let root=ptr::addr_of_mut!(ROOT);
    let low=ptr::addr_of_mut!(LOW);
    let rt=ptr::addr_of_mut!(RAM);
    let im=ptr::addr_of_mut!(IMAGE);
    let al2=ptr::addr_of_mut!(ALIAS_L2);
    let al3=ptr::addr_of_mut!(ALIAS_L3);
    set(root,0,table(low));set(root,1,table(rt));set(root,2,table(al2));
    set(low,l2(crate::board::GICD as u64),(crate::board::GICD as u64) | DEVICE | 1);
    set(low,l2(crate::board::UART as u64),(crate::board::UART as u64) | DEVICE | 1);
    for pa in (ram.start..ram.end).step_by(BLOCK as usize) {
        set(rt,l2(pa),pa | DATA | 1);
    }
    set(rt,l2(image.start),table(im));
    let text=Range{start:ptr::addr_of!(__text_start) as u64,end:ptr::addr_of!(__text_end) as u64};
    let ro=Range{start:ptr::addr_of!(__rodata_start) as u64,end:ptr::addr_of!(__rodata_end) as u64};
    for i in 0..512 {
        let pa=image.start+i as u64*PAGE;
        let flags=if pa>=text.start&&pa<text.end {NORMAL|RO}
            else if pa>=ro.start&&pa<ro.end {DATA|RO} else {DATA};
        set(im,i,pa|flags|3);
    }
    set(al2,0,table(al3));
    // MAIR: normal WBWA at index 0, Device-nGnRnE at index 1.
    let mair=0xffu64;
    // 39-bit TTBR0 VA, 4K TG0, inner-shareable WBWA, TTBR1 disabled, 32-bit PA.
    let tcr=25u64|(1<<8)|(1<<10)|(3<<12)|(25<<16)|(1<<23)|(2<<30);
    unsafe {
        asm!("dsb sy","msr mair_el1, {}","msr tcr_el1, {}","msr ttbr0_el1, {}",
             "msr ttbr1_el1, xzr","isb",in(reg)mair,in(reg)tcr,in(reg)root as u64,options(nostack));
        tlb_flush();
        let mut s:u64;
        asm!("mrs {}, sctlr_el1",out(reg)s,options(nomem,nostack));
        s|=1|(1<<2)|(1<<12)|(1<<19); // M, C, I, WXN
        asm!("msr sctlr_el1, {}","isb",in(reg)s,options(nostack));
        asm!("mrs {}, sctlr_el1",out(reg)s,options(nomem,nostack));
        if s&1==0 {crate::fail("MMU disabled");}
    }
    crate::print("MMU_ENABLED\n");
}
fn unmap() {
    set(ptr::addr_of_mut!(ALIAS_L3),0,0);
    tlb_flush();
}
fn map(pa:u64,ro:bool) {
    if pa%PAGE!=0 {crate::fail("alias alignment");}
    unmap(); // break-before-make, including permission changes.
    set(ptr::addr_of_mut!(ALIAS_L3),0,pa|DATA|3|if ro{RO}else{0});
    tlb_flush();
}
pub fn handle_fault(frame:&mut crate::arch::Frame,esr:u64,far:u64)->bool {
    let mode=unsafe{ptr::read_volatile(ptr::addr_of!(EXPECT))};
    let ec=esr>>26;
    let fsc=esr&0x3f;
    let write=esr&(1<<6)!=0;
    if mode==0||ec!=0x25||far!=ALIAS||esr&(1<<10)!=0 {return false;}
    let valid=if mode==1 {write&&fsc==15&&frame.elr==ptr::addr_of!(probe_write_fault) as u64}
        else {mode==2&&!write&&fsc==7&&frame.elr==ptr::addr_of!(probe_read_fault) as u64};
    if !valid{return false;}
    unsafe{
        ptr::write_volatile(ptr::addr_of_mut!(EXPECT),0);
        let n=ptr::read_volatile(ptr::addr_of!(FAULTS));
        ptr::write_volatile(ptr::addr_of_mut!(FAULTS),n+1);
    }
    frame.elr+=4;
    true
}
pub fn exercise(pool:&mut PagePool<2048>) {
    let initial=pool.stats();
    let pa=pool.allocate().unwrap_or_else(|_|crate::fail("VM page allocation"));
    map(pa,false);
    unsafe {
        ptr::write_volatile(pa as *mut u64,0x123456789abcdef0);
        if ptr::read_volatile(ALIAS as *const u64)!=0x123456789abcdef0 {crate::fail("alias read");}
        ptr::write_volatile(ALIAS as *mut u64,0xfedcba9876543210);
        if ptr::read_volatile(pa as *const u64)!=0xfedcba9876543210 {crate::fail("alias write");}
    }
    map(pa,true);
    unsafe{
        ptr::write_volatile(ptr::addr_of_mut!(EXPECT),1);
        probe_write(ALIAS,0);
        if ptr::read_volatile(ptr::addr_of!(EXPECT))!=0||ptr::read_volatile(pa as *const u64)!=0xfedcba9876543210 {
            crate::fail("read-only fault");
        }
    }
    unmap();
    unsafe {
        ptr::write_volatile(ptr::addr_of_mut!(EXPECT),2);
        probe_read(ALIAS);
        if ptr::read_volatile(ptr::addr_of!(EXPECT))!=0||ptr::read_volatile(ptr::addr_of!(FAULTS))!=2 {
            crate::fail("unmapped fault");
        }
    }
    if pool.free(pa).is_err()||pool.stats()!=initial {crate::fail("VM page leak");}
    crate::print("VM_ALIAS_OK\nVM_PERMISSION_FAULT_OK\nVM_UNMAPPED_FAULT_OK\n");
}
