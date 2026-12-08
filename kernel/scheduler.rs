// SPDX-License-Identifier: CC0-1.0
//! Three preempted EL1 workloads and bounded IPC, QEMU single core.
use core::ptr;
use phoneai_kernel::task::{Scheduler,State,Mailbox,Message,Error};
use crate::{arch::{self, Frame},board};
const N:usize=3;
const LIMIT:u64=121; // 120 actual task slices plus boot->first dispatch.
const STACK_BYTES:usize=16384;
#[repr(C,align(4096))]
struct Stack([u8;STACK_BYTES]);
static mut STACKS:[Stack;N]=[Stack([0;STACK_BYTES]),Stack([0;STACK_BYTES]),Stack([0;STACK_BYTES])];
static mut PROGRESS:[u64;N]=[0;N];
static mut FRAMES:[usize;N]=[0;N];
static mut POLICY:Scheduler<N>=Scheduler::new();
static mut MAIL:Mailbox<8>=Mailbox::new();
static mut BOOT:usize=0;
static mut CURRENT:usize=N;
static mut TICKS:u64=0;
static mut SWITCHES:u64=0;
static mut LAST:u64=0;
static mut INTERVAL:u64=0;
static mut RUNTIME:[u64;N]=[0;N];
static mut SEEN:[u64;N]=[0;N];
static mut SLICES:[u64;N]=[0;N];
static mut SENT:u64=0;
static mut RECEIVED:u64=0;
static mut FULL:u64=0;
static mut EMPTY:u64=0;
static mut DONE:bool=false;
extern "C"{static task_entry:u8;static task_ipc_trap:u8;}
fn stack_bounds(id:usize)->(usize,usize){
    let base=unsafe{ptr::addr_of!(STACKS).cast::<Stack>().add(id) as usize};
    (base,base+STACK_BYTES)
}
fn progress_ptr(id:usize)->*mut u64{unsafe{ptr::addr_of_mut!(PROGRESS).cast::<u64>().add(id)}}
fn vector_sentinel(id:usize, reg:usize)->[u64;2]{
    let v=((id as u64+1)<<48)|(reg as u64+1);
    [v,!v]
}
fn seed(id:usize)->usize{
    let (_,top)=stack_bounds(id);
    let f=(top-core::mem::size_of::<Frame>()) as *mut Frame;
    let mut regs=[0;31];
    regs[19]=progress_ptr(id) as u64;
    regs[20]=0x1234+id as u64;regs[21]=0x5678+id as u64;regs[22]=0x9abc+id as u64;
    regs[23]=id as u64;
    let q=core::array::from_fn(|reg|vector_sentinel(id,reg));
    unsafe{ptr::write(f,Frame{regs,elr:ptr::addr_of!(task_entry) as u64,spsr:0x345,pad:0,
        q,fpcr:(id as u64)<<22,fpsr:1u64<<id});}
    f as usize
}
/// Called only from the masked synchronous exception handler. Sender is kernel-derived.
pub fn ipc(frame:&mut Frame)->bool{
    unsafe{
        if CURRENT>=N||frame.elr!=ptr::addr_of!(task_ipc_trap) as u64{return false;}
        let q=&mut *ptr::addr_of_mut!(MAIL);
        match CURRENT{
            0=>match q.send(Message{sender:CURRENT,value:SENT+1}){
                Ok(())=>{SENT+=1;frame.regs[0]=1;}
                Err(Error::Full)=>{FULL+=1;frame.regs[0]=0;}
                _=>crate::fail("IPC send")
            },
            1=>match q.receive(){
                Ok(m)=>{if m.sender!=0||m.value!=RECEIVED+1{crate::fail("IPC sequence");}
                    RECEIVED+=1;frame.regs[0]=1;}
                Err(Error::Empty)=>{EMPTY+=1;frame.regs[0]=0;}
                _=>crate::fail("IPC receive")
            },
            _=>return false
        }
        frame.elr+=4;true
    }
}
#[no_mangle]
extern "C" fn irq_dispatch(frame:*mut Frame)->*mut Frame{
    let token=board::acknowledge();let id=token&0x3ff;
    if id==1023{return frame;}
    if id!=board::TIMER_IRQ{board::end(token);crate::fail("unexpected IRQ");}
    let now=arch::counter();
    unsafe{
        if now<=LAST||DONE{crate::fail("timer monotonicity");}
        let delta=now-LAST;LAST=now;TICKS+=1;
        let policy=&mut *ptr::addr_of_mut!(POLICY);
        if CURRENT<N{
            let task=CURRENT;let (bottom,top)=stack_bounds(task);let addr=frame as usize;
            if addr<bottom||addr>top-core::mem::size_of::<Frame>()||addr%16!=0{crate::fail("task frame bounds");}
            let r=&*frame;
            if r.regs[19]!=progress_ptr(task) as u64||r.regs[20]!=0x1234+task as u64
                ||r.regs[21]!=0x5678+task as u64||r.regs[22]!=0x9abc+task as u64||r.regs[23]!=task as u64{
                crate::fail("task register corruption");
            }
            if r.fpcr!=((task as u64)<<22)||r.fpsr!=(1u64<<task)
                ||r.q.iter().enumerate().any(|(reg,q)|*q!=vector_sentinel(task,reg)){
                crate::fail("FP/SIMD context corruption");
            }
            let progress=ptr::read_volatile(progress_ptr(task));
            if progress<=SEEN[task]{crate::fail("task did not progress");}
            SEEN[task]=progress;FRAMES[task]=addr;RUNTIME[task]+=delta;SLICES[task]+=1;
            if policy.finish_slice(State::Ready)!=Ok(task){crate::fail("task state");}
        }else{BOOT=frame as usize;}
        let next=if TICKS>=LIMIT{
            arch::timer_stop();board::gic_stop();
            ptr::write_volatile(ptr::addr_of_mut!(DONE),true);CURRENT=N;BOOT
        }else{
            CURRENT=policy.next().ok().flatten().unwrap_or_else(||crate::fail("no runnable task"));
            arch::timer_deadline(now+INTERVAL);FRAMES[CURRENT]
        };
        SWITCHES+=1;board::end(token);next as *mut Frame
    }
}
pub fn run(){
    arch::irq_disable();arch::timer_stop();board::gic_init();
    let freq=arch::frequency();if freq<1000{crate::fail("timer frequency");}
    unsafe{
        let p=&mut *ptr::addr_of_mut!(POLICY);
        for (id,w) in [3,2,1].into_iter().enumerate(){
            p.create(id,w).unwrap_or_else(|_|crate::fail("task create"));FRAMES[id]=seed(id);
        }
        INTERVAL=freq/100;LAST=arch::counter();arch::timer_deadline(LAST+INTERVAL);
    }
    arch::irq_enable();
    while !unsafe{ptr::read_volatile(ptr::addr_of!(DONE))}{
        unsafe{core::arch::asm!("yield",options(nomem,nostack));}
    }
    arch::irq_disable();
    unsafe{
        if TICKS!=LIMIT||SWITCHES!=LIMIT||SLICES!=[60,40,20]||SEEN[0]==0||SEEN[1]==0||SEEN[2]==0
            ||RUNTIME[0]==0||RUNTIME[1]==0||RUNTIME[2]==0{crate::fail("scheduler acceptance");}
        let q=&mut *ptr::addr_of_mut!(MAIL);
        if RECEIVED<8||SENT-RECEIVED!=q.len() as u64||FULL==0||EMPTY==0{crate::fail("IPC accounting");}
        crate::field("TIMER_HZ=",freq);crate::field("IRQ_TICKS=",TICKS);crate::field("TASK_SWITCHES=",SWITCHES);
        for id in 0..N{
            crate::print("TASK");crate::num(id as u64);crate::field("_PROGRESS=",SEEN[id]);
            crate::print("TASK");crate::num(id as u64);crate::field("_COUNTER_TICKS=",RUNTIME[id]);
            crate::print("TASK");crate::num(id as u64);crate::field("_SLICES=",SLICES[id]);
        }
        crate::field("IPC_SENT=",SENT);crate::field("IPC_RECEIVED=",RECEIVED);
        crate::field("IPC_PENDING=",q.len() as u64);crate::field("IPC_FULL=",FULL);crate::field("IPC_EMPTY=",EMPTY);
    }
    crate::print("GIC_TIMER_OK\nSCHEDULER_OK\nQOS_WEIGHTED_OK\nIPC_FIFO_OK\nFPSIMD_CONTEXT_OK\n");
}
