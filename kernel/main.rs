// SPDX-License-Identifier: CC0-1.0
#![no_std]
#![no_main]
use core::{arch::{asm,global_asm},panic::PanicInfo,ptr,slice};
use phoneai_kernel::{dtb,memory::{PagePool,Range,Error,PAGE}};
mod arch;
mod board;
mod vm;
mod scheduler;
mod acceptance;
mod tensor_acceptance;
mod gguf_acceptance;
global_asm!(include_str!("../arch/aarch64/entry.S"));
use board::{UART,DTB};
#[no_mangle] static mut exception_count:u64=0;
static mut POOL:PagePool<2048>=PagePool::new();
extern "C" {static vectors:u8;static __image_start:u8;static __image_end:u8;}
fn write_reg(index:usize,v:u32){unsafe{ptr::write_volatile((UART+index*4) as *mut u32,v)}}
fn read_reg(index:usize)->u32{unsafe{ptr::read_volatile((UART+index*4) as *const u32)}}
fn put(c:u8){while read_reg(6)&(1<<5)!=0{}write_reg(0,c as u32);}
fn print(s:&str){for c in s.bytes(){if c==b'\n'{put(b'\r');}put(c);}}
fn num(mut v:u64){
    let mut buf=[0u8;20];let mut i=20;
    loop{i-=1;buf[i]=b'0'+(v%10) as u8;v/=10;if v==0{break;}}
    for c in &buf[i..]{put(*c);}
}
fn field(name:&str,v:u64){print(name);num(v);print("\n");}
fn exit(code:u64)->!{
    let args=[0x20026u64,code];
    unsafe{asm!("hlt #0xf000",inout("x0") 0x20u64=>_,in("x1") args.as_ptr(),options(nostack));}
    loop{unsafe{asm!("wfe",options(nomem,nostack));}}
}
fn fail(msg:&str)->!{print("BOOT_FAIL ");print(msg);print("\n");exit(1)}
#[panic_handler]fn panic(_: &PanicInfo)->!{fail("PANIC")}
#[no_mangle]extern "C" fn exception_fatal(esr:u64,far:u64,elr:u64,spsr:u64)->!{
    field("ESR=",esr);field("FAR=",far);field("ELR=",elr);field("SPSR=",spsr);
    fail("unexpected exception")
}
#[no_mangle]extern "C" fn sync_dispatch(frame:*mut arch::Frame,esr:u64,far:u64)->*mut arch::Frame{
    let f=unsafe{&mut *frame};
    if esr>>26==0x3c&&esr&0xffff==0x42{
        unsafe{let n=ptr::read_volatile(ptr::addr_of!(exception_count));ptr::write_volatile(ptr::addr_of_mut!(exception_count),n+1);}
        f.elr+=4;
    }else if esr>>26==0x3c&&esr&0xffff==0x43&&scheduler::ipc(f){
        // IPC trap validated and advanced by scheduler.
    }else if !vm::handle_fault(f,esr,far){
        exception_fatal(esr,far,f.elr,f.spsr);
    }
    frame
}
#[no_mangle]extern "C" fn kernel_main()->!{
    write_reg(12,0);write_reg(17,0x7ff);write_reg(9,13);write_reg(10,1);write_reg(11,0x70);write_reg(12,0x301);
    print("PhoneAI-OS Rust foundation\n");
    let el:u64;unsafe{asm!("mrs {}, CurrentEL",out(reg)el,options(nomem,nostack));}
    field("ENTRY_EL=",el>>2);
    if el>>2!=1{fail("only EL1 accepted in this slice");}
    if !arch::init_fpsimd(){fail("FP/SIMD unavailable");}
    print("FPSIMD_EL1_ENABLED\n");
    let v=ptr::addr_of!(vectors) as u64;
    if v%2048!=0{fail("vector alignment");}
    unsafe{asm!("msr vbar_el1, {}","isb",in(reg)v,options(nostack));asm!("brk #0x42",options(nostack));}
    if unsafe{ptr::read_volatile(ptr::addr_of!(exception_count))}!=1{fail("exception count");}
    print("EXCEPTION_RECOVERY_OK\n");
    // QEMU direct ELF contract: DTB at RAM base. Bound to the 2 MiB image gap.
    let header=unsafe{slice::from_raw_parts(DTB as *const u8,40)};
    let len=dtb::total_size(header).unwrap_or_else(|_|fail("DTB header"));
    let bytes=unsafe{slice::from_raw_parts(DTB as *const u8,len)};
    let info=dtb::parse(bytes).unwrap_or_else(|_|fail("DTB structure"));
    if info.ram_count!=1||info.ram[0].start!=DTB as u64{fail("single QEMU RAM range required");}
    let ram=info.ram[0];let image=Range{start:ptr::addr_of!(__image_start) as u64,end:ptr::addr_of!(__image_end) as u64};
    let dtb_range=Range::from_size(DTB as u64,len as u64).unwrap_or_else(||fail("DTB range"));
    if image.overlaps(dtb_range)||image.start<ram.start||image.end>ram.end||dtb_range.end>ram.end{fail("image map");}
    let mut reserves=[Range::EMPTY;34];
    let n=info.reserved_count;
    reserves[..n].copy_from_slice(&info.reserved[..n]);
    reserves[n]=dtb_range;reserves[n+1]=image;
    for r in &reserves[..n]{if r.overlaps(image){fail("firmware reservation overlaps image");}}
    print("DTB_VALIDATED\n");field("RAM_BYTES=",ram.end-ram.start);
    let pool=unsafe{&mut *ptr::addr_of_mut!(POOL)};
    pool.configure(ram,&reserves[..n+2]).unwrap_or_else(|_|fail("allocator configure"));
    let initial=pool.stats();
    if initial.0==0||initial.0+initial.1+initial.2!=(ram.end-ram.start) as usize/PAGE as usize{fail("accounting");}
    let a=pool.allocate().unwrap_or_else(|_|fail("allocation"));
    let b=pool.allocate().unwrap_or_else(|_|fail("allocation"));
    if a==b||a%PAGE!=0||b%PAGE!=0{fail("page uniqueness");}
    for p in [a,b]{
        let r=Range{start:p,end:p+PAGE};if reserves[..n+2].iter().any(|x|x.overlaps(r)){fail("reserved page");}
        unsafe{ptr::write_volatile(p as *mut u64,0x50484f4e454149);}
        if unsafe{ptr::read_volatile(p as *const u64)}!=0x50484f4e454149{fail("RAM probe");}
    }
    if pool.free(a).is_err()||pool.free(a)!=Err(Error::NotAllocated)||pool.allocate()!=Ok(a)
        ||pool.free(a).is_err()||pool.free(b).is_err()||pool.stats()!=initial{fail("free/reuse");}
    let mut small=PagePool::<1>::new();
    if small.configure(Range{start:0,end:2*PAGE},&[Range{start:0,end:PAGE}]).is_err()
        ||small.allocate()!=Ok(PAGE)||small.allocate()!=Err(Error::Exhausted)
        ||small.free(0)!=Err(Error::Reserved){fail("exhaustion");}
    field("FREE_PAGES=",initial.0 as u64);field("RESERVED_PAGES=",initial.1 as u64);
    print("ALLOCATOR_OK\n");
    vm::enable(ram,image);
    vm::exercise(pool);
    acceptance::run(pool);
    tensor_acceptance::run();
    gguf_acceptance::run();
    scheduler::run();
    print("PHONEAI_BOOT_OK\n");exit(0)
}
