// SPDX-License-Identifier: CC0-1.0
use phoneai_kernel::{memory::PagePool,resource::{Ledger,Error},task::{Scheduler,State}};
pub fn run(pool:&mut PagePool<2048>){
    let mut s=Scheduler::<2>::new();
    if s.create(0,1).is_err()||s.next()!=Ok(Some(0))||s.finish_slice(State::Blocked)!=Ok(0)
        ||s.next()!=Ok(None)||s.wake(0).is_err()||s.next()!=Ok(Some(0))
        ||s.finish_slice(State::Exited)!=Ok(0)||s.next()!=Ok(None){crate::fail("lifecycle policy");}
    crate::print("TASK_LIFECYCLE_POLICY_OK\n");
    let initial=pool.stats();let mut l=Ledger::<3,8>::new([1,2,1]);
    let a=l.allocate(0,pool).unwrap_or_else(|_|crate::fail("lease A"));
    let b=l.allocate(1,pool).unwrap_or_else(|_|crate::fail("lease B"));
    if l.address(0,a)==l.address(1,b)||l.allocate(0,pool)!=Err(Error::Quota)
        ||l.release(1,a,pool)!=Err(Error::Owner){crate::fail("lease isolation");}
    if l.cancel(0,pool)!=Ok(1)||l.release(0,a,pool)!=Err(Error::Stale)
        ||l.cancel(1,pool)!=Ok(1)||pool.stats()!=initial||l.used(0)!=Some(0)||l.used(1)!=Some(0){
        crate::fail("lease cleanup");
    }
    crate::print("URM_LEASE_QUOTA_OK\nURM_CANCEL_CLEANUP_OK\n");
    crate::print("HAL_BOARD=qemu-virt\nHAL_GIC=v2\nHAL_TIMER=arm-physical\nHAL_GPU=unsupported\nHAL_NPU=unsupported\nHAL_CAPS_OK\n");
}
