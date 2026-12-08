// SPDX-License-Identifier: CC0-1.0
//! Two-task preemptive proof, single CPU, EL1, no FP/SIMD.
use core::ptr;
use crate::{arch::{self, Frame},board};
const LIMIT:u64=120;
const STACK_BYTES:usize=16384;
#[repr(align(4096))]
struct Stack([u8;STACK_BYTES]);
static mut STACK0:Stack=Stack([0;STACK_BYTES]);
static mut STACK1:Stack=Stack([0;STACK_BYTES]);
static mut PROGRESS:[u64;2]=[0;2];
static mut FRAMES:[usize;2]=[0;2];
static mut BOOT:usize=0;
static mut CURRENT:usize=2;
static mut TICKS:u64=0;
static mut SWITCHES:u64=0;
static mut LAST:u64=0;
static mut INTERVAL:u64=0;
static mut RUNTIME:[u64;2]=[0;2];
static mut SEEN:[u64;2]=[0;2];
static mut DONE:bool=false;
extern "C"{static task_entry:u8;}
fn stack_bounds(id:usize)->(usize,usize){
    // Raw address only: each stack is exclusively owned by its task on this CPU.
    let base=if id==0{ptr::addr_of!(STACK0) as usize}else{ptr::addr_of!(STACK1) as usize};
    (base,base+STACK_BYTES)
}
fn progress_ptr(id:usize)->*mut u64{
    unsafe{ptr::addr_of_mut!(PROGRESS).cast::<u64>().add(id)}
}
fn seed(id:usize)->usize{
    let (_,top)=stack_bounds(id);
    let f=(top-core::mem::size_of::<Frame>()) as *mut Frame;
    let mut regs=[0;31];
    regs[19]=progress_ptr(id) as u64;
    regs[20]=0x1234+id as u64;
    regs[21]=0x5678+id as u64;
    regs[22]=0x9abc+id as u64;
    unsafe{ptr::write(f,Frame{regs,elr:ptr::addr_of!(task_entry) as u64,spsr:0x345,pad:0});}
    f as usize
}
#[no_mangle]
extern "C" fn irq_dispatch(frame:*mut Frame)->*mut Frame{
    let token=board::acknowledge();
    let id=token&0x3ff;
    if id==1023{return frame;}
    if id!=board::TIMER_IRQ{board::end(token);crate::fail("unexpected IRQ");}
    let now=arch::counter();
    unsafe{
        if now<=LAST||DONE{crate::fail("timer monotonicity");}
        let delta=now-LAST;
        LAST=now;
        TICKS+=1;
        if CURRENT<2{
            let task=CURRENT;
            let (bottom,top)=stack_bounds(task);
            let addr=frame as usize;
            if addr<bottom||addr>top-core::mem::size_of::<Frame>()||addr%16!=0{crate::fail("task frame bounds");}
            let r=&*frame;
            if r.regs[19]!=progress_ptr(task) as u64||r.regs[20]!=0x1234+task as u64
                ||r.regs[21]!=0x5678+task as u64||r.regs[22]!=0x9abc+task as u64{
                crate::fail("task register corruption");
            }
            let progress=ptr::read_volatile(progress_ptr(task));
            if progress<=SEEN[task]{crate::fail("task did not progress");}
            SEEN[task]=progress;
            FRAMES[task]=addr;
            RUNTIME[task]+=delta;
        }else{BOOT=frame as usize;}
        let next=if TICKS>=LIMIT{
            arch::timer_stop();
            board::gic_stop();
            ptr::write_volatile(ptr::addr_of_mut!(DONE),true);
            CURRENT=2;
            BOOT
        }else{
            CURRENT=if CURRENT==0{1}else{0};
            arch::timer_deadline(now+INTERVAL);
            FRAMES[CURRENT]
        };
        SWITCHES+=1;
        board::end(token);
        next as *mut Frame
    }
}
pub fn run(){
    arch::irq_disable();
    arch::timer_stop();
    board::gic_init();
    let freq=arch::frequency();
    if freq<1000{crate::fail("timer frequency");}
    let interval=freq/100; // 10 ms tick; 120 ticks ~1.2 s on the virtual counter.
    unsafe{
        FRAMES=[seed(0),seed(1)];
        INTERVAL=interval;
        LAST=arch::counter();
        arch::timer_deadline(LAST+interval);
    }
    arch::irq_enable();
    // Avoid a lost-wakeup race when the final IRQ disables the timer.
    while !unsafe{ptr::read_volatile(ptr::addr_of!(DONE))}{
        unsafe{core::arch::asm!("yield",options(nomem,nostack));}
    }
    arch::irq_disable();
    unsafe{
        if TICKS!=LIMIT||SWITCHES<LIMIT||SEEN[0]==0||SEEN[1]==0||RUNTIME[0]==0||RUNTIME[1]==0{
            crate::fail("scheduler acceptance");
        }
        crate::field("TIMER_HZ=",freq);
        crate::field("IRQ_TICKS=",TICKS);
        crate::field("TASK_SWITCHES=",SWITCHES);
        crate::field("TASK0_PROGRESS=",SEEN[0]);
        crate::field("TASK1_PROGRESS=",SEEN[1]);
        crate::field("TASK0_COUNTER_TICKS=",RUNTIME[0]);
        crate::field("TASK1_COUNTER_TICKS=",RUNTIME[1]);
    }
    crate::print("GIC_TIMER_OK\nSCHEDULER_OK\n");
}
