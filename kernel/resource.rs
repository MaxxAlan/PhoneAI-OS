// SPDX-License-Identifier: CC0-1.0
//! Single-owner page lease ledger; no shared-page or DMA support yet.
use crate::memory::PagePool;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error { Owner, Quota, Capacity, Allocation, Stale, Accounting }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lease { slot: usize, generation: u64 }
#[derive(Clone, Copy)]
struct Entry { owner: usize, address: u64, generation: u64, active: bool }
impl Entry { const EMPTY: Self=Self{owner:0,address:0,generation:0,active:false}; }
pub struct Ledger<const OWNERS: usize,const SLOTS:usize>{
    entries:[Entry;SLOTS], used:[usize;OWNERS], quota:[usize;OWNERS],
}
impl<const O:usize,const S:usize> Ledger<O,S>{
    pub const fn new(quota:[usize;O])->Self{Self{entries:[Entry::EMPTY;S],used:[0;O],quota}}
    pub fn used(&self,owner:usize)->Option<usize>{self.used.get(owner).copied()}
    pub fn allocate<const W:usize>(&mut self,owner:usize,pool:&mut PagePool<W>)->Result<Lease,Error>{
        let used=*self.used.get(owner).ok_or(Error::Owner)?;
        if used>=self.quota[owner]{return Err(Error::Quota);}
        let slot=self.entries.iter().position(|e|!e.active&&e.generation<u64::MAX).ok_or(Error::Capacity)?;
        let address=pool.allocate().map_err(|_|Error::Allocation)?;
        let generation=self.entries[slot].generation+1;
        self.entries[slot]=Entry{owner,address,generation,active:true};self.used[owner]+=1;
        Ok(Lease{slot,generation})
    }
    fn entry(&self,owner:usize,lease:Lease)->Result<Entry,Error>{
        let e=*self.entries.get(lease.slot).ok_or(Error::Stale)?;
        if !e.active||e.generation!=lease.generation{return Err(Error::Stale);}
        if e.owner!=owner{return Err(Error::Owner);}Ok(e)
    }
    pub fn address(&self,owner:usize,lease:Lease)->Result<u64,Error>{Ok(self.entry(owner,lease)?.address)}
    pub fn release<const W:usize>(&mut self,owner:usize,lease:Lease,pool:&mut PagePool<W>)->Result<(),Error>{
        let e=self.entry(owner,lease)?;
        if self.used[owner]==0{return Err(Error::Accounting);}
        pool.free(e.address).map_err(|_|Error::Accounting)?;
        self.entries[lease.slot].active=false;self.used[owner]-=1;Ok(())
    }
    pub fn cancel<const W:usize>(&mut self,owner:usize,pool:&mut PagePool<W>)->Result<usize,Error>{
        if owner>=O{return Err(Error::Owner);}
        let mut n=0;
        for slot in 0..S{
            let e=self.entries[slot];
            if e.active&&e.owner==owner{self.release(owner,Lease{slot,generation:e.generation},pool)?;n+=1;}
        }
        Ok(n)
    }
}
#[cfg(test)]
mod tests{
    use super::*;use crate::memory::{Range,PAGE};
    #[test] fn ownership_quota_and_cleanup(){
        let mut p=PagePool::<1>::new();p.configure(Range{start:PAGE,end:9*PAGE},&[]).unwrap();
        let initial=p.stats();let mut l=Ledger::<2,4>::new([1,2]);
        let a=l.allocate(0,&mut p).unwrap();let b=l.allocate(1,&mut p).unwrap();
        assert_ne!(l.address(0,a).unwrap(),l.address(1,b).unwrap());
        assert_eq!(l.allocate(0,&mut p),Err(Error::Quota));
        assert_eq!(l.release(1,a,&mut p),Err(Error::Owner));
        assert_eq!(l.cancel(0,&mut p),Ok(1));assert_eq!(l.release(0,a,&mut p),Err(Error::Stale));
        let c=l.allocate(0,&mut p).unwrap();assert_ne!(a,c);
        assert_eq!(l.cancel(1,&mut p),Ok(1));assert_eq!(l.release(0,c,&mut p),Ok(()));
        assert_eq!(p.stats(),initial);assert_eq!(l.used(0),Some(0));assert_eq!(l.used(1),Some(0));
    }
    #[test] fn capacity_and_invalid_owner(){
        let mut p=PagePool::<1>::new();p.configure(Range{start:PAGE,end:4*PAGE},&[]).unwrap();
        let mut l=Ledger::<1,1>::new([2]);let a=l.allocate(0,&mut p).unwrap();
        assert_eq!(l.allocate(1,&mut p),Err(Error::Owner));assert_eq!(l.allocate(0,&mut p),Err(Error::Capacity));
        l.release(0,a,&mut p).unwrap();assert_eq!(p.stats(),(3,0,0));
    }
}
