// SPDX-License-Identifier: CC0-1.0
pub const PAGE: u64 = 4096;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Range { pub start: u64, pub end: u64 }
impl Range {
    pub const EMPTY: Self = Self { start: 0, end: 0 };
    pub fn from_size(start: u64, size: u64) -> Option<Self> {
        let end = start.checked_add(size)?;
        if size == 0 { return None; }
        Some(Self { start, end })
    }
    pub fn overlaps(self, other: Self) -> bool {
        self.start < other.end && other.start < self.end
    }
}
#[derive(Debug, PartialEq, Eq)]
pub enum Error { Invalid, Capacity, Exhausted, Reserved, NotAllocated }

/// Single-owner, single-core bitmap. Separate immutable reservations and active leases.
pub struct PagePool<const WORDS: usize> {
    base: u64, pages: usize, cursor: usize,
    reserved: [u64; WORDS], used: [u64; WORDS],
}
impl<const WORDS: usize> PagePool<WORDS> {
    pub const fn new() -> Self {
        Self { base: 0, pages: 0, cursor: 0, reserved: [0; WORDS], used: [0; WORDS] }
    }
    pub fn configure(&mut self, ram: Range, reservations: &[Range]) -> Result<(), Error> {
        if self.pages != 0 || ram.start >= ram.end { return Err(Error::Invalid); }
        let base = ram.start.checked_add(PAGE - 1).ok_or(Error::Invalid)? & !(PAGE - 1);
        let end = ram.end & !(PAGE - 1);
        let count = end.checked_sub(base).ok_or(Error::Invalid)? / PAGE;
        if count == 0 || count > (WORDS as u64).checked_mul(64).ok_or(Error::Capacity)? {
            return Err(Error::Capacity);
        }
        if reservations.iter().any(|r| r.start >= r.end) { return Err(Error::Invalid); }
        self.base = base;
        self.pages = count as usize;
        for r in reservations {
            let lo = r.start.max(base);
            let hi = r.end.min(end);
            if lo >= hi { continue; }
            let first = ((lo - base) / PAGE) as usize;
            let last = ((hi - 1 - base) / PAGE) as usize;
            for i in first..=last { self.reserved[i / 64] |= 1 << (i % 64); }
        }
        Ok(())
    }
    pub fn allocate(&mut self) -> Result<u64, Error> {
        for off in 0..self.pages {
            let i = (self.cursor + off) % self.pages;
            let bit = 1u64 << (i % 64);
            if (self.reserved[i / 64] | self.used[i / 64]) & bit == 0 {
                self.used[i / 64] |= bit;
                self.cursor = (i + 1) % self.pages;
                return Ok(self.base + i as u64 * PAGE);
            }
        }
        Err(Error::Exhausted)
    }
    pub fn free(&mut self, addr: u64) -> Result<(), Error> {
        let delta = addr.checked_sub(self.base).ok_or(Error::Invalid)?;
        if delta % PAGE != 0 || delta / PAGE >= self.pages as u64 { return Err(Error::Invalid); }
        let i = (delta / PAGE) as usize;
        let bit = 1u64 << (i % 64);
        if self.reserved[i / 64] & bit != 0 { return Err(Error::Reserved); }
        if self.used[i / 64] & bit == 0 { return Err(Error::NotAllocated); }
        self.used[i / 64] &= !bit;
        self.cursor = i;
        Ok(())
    }
    pub fn stats(&self) -> (usize, usize, usize) {
        let reserved = self.reserved.iter().map(|v| v.count_ones() as usize).sum::<usize>();
        let used = self.used.iter().map(|v| v.count_ones() as usize).sum::<usize>();
        (self.pages - reserved - used, reserved, used)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn reserve_exhaust_reuse() {
        let mut p = PagePool::<1>::new();
        p.configure(Range { start: 0x1000, end: 0x5000 },
            &[Range { start: 0x2001, end: 0x3001 }]).unwrap();
        assert_eq!(p.stats(), (2,2,0));
        assert_eq!(p.free(0x2000), Err(Error::Reserved));
        let a = p.allocate().unwrap();
        let b = p.allocate().unwrap();
        assert_ne!(a,b);
        assert_eq!(p.allocate(), Err(Error::Exhausted));
        p.free(a).unwrap();
        assert_eq!(p.free(a), Err(Error::NotAllocated));
        assert_eq!(p.allocate(), Ok(a));
        assert_eq!(p.free(a+1), Err(Error::Invalid));
        assert_eq!(p.stats(), (0,2,2));
    }
    #[test] fn reject_overflow_and_capacity() {
        assert_eq!(Range::from_size(u64::MAX,2),None);
        let mut p=PagePool::<1>::new();
        assert_eq!(p.configure(Range {start:0,end:65*PAGE}, &[]), Err(Error::Capacity));
        assert_eq!(p.configure(Range {start:10,end:9}, &[]), Err(Error::Invalid));
    }
    #[test] fn overlapping_reservations_count_once() {
        let mut p=PagePool::<1>::new();
        let r=Range {start:PAGE,end:3*PAGE};
        p.configure(Range {start:0,end:4*PAGE}, &[r,r]).unwrap();
        assert_eq!(p.stats(),(2,2,0));
        assert_eq!(p.configure(r,&[]),Err(Error::Invalid));
    }
}
