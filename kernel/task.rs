// SPDX-License-Identifier: CC0-1.0
//! Bounded weighted round-robin policy. One owner; no heap or hardware dependency.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State { Empty, Ready, Running, Blocked, Exited }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error { Invalid, Busy, NotRunning, Full, Empty }
#[derive(Clone, Copy)]
struct Slot { state: State, weight: u8, credit: u8 }
impl Slot { const EMPTY: Self = Self { state: State::Empty, weight: 0, credit: 0 }; }
pub struct Scheduler<const N: usize> { slots: [Slot; N], cursor: usize, running: Option<usize> }
impl<const N: usize> Scheduler<N> {
    pub const fn new() -> Self { Self { slots: [Slot::EMPTY; N], cursor: 0, running: None } }
    pub fn state(&self, id: usize) -> Option<State> { self.slots.get(id).map(|s| s.state) }
    pub fn create(&mut self, id: usize, weight: u8) -> Result<(), Error> {
        let s = self.slots.get_mut(id).ok_or(Error::Invalid)?;
        if !(1..=8).contains(&weight) { return Err(Error::Invalid); }
        if s.state != State::Empty { return Err(Error::Busy); }
        *s = Slot { state: State::Ready, weight, credit: weight }; Ok(())
    }
    pub fn wake(&mut self, id: usize) -> Result<(), Error> {
        let s = self.slots.get_mut(id).ok_or(Error::Invalid)?;
        if s.state != State::Blocked { return Err(Error::Invalid); }
        s.state = State::Ready; s.credit = s.weight; Ok(())
    }
    pub fn finish_slice(&mut self, state: State) -> Result<usize, Error> {
        if !matches!(state, State::Ready | State::Blocked | State::Exited) { return Err(Error::Invalid); }
        let id = self.running.take().ok_or(Error::NotRunning)?;
        self.slots[id].state = state; Ok(id)
    }
    pub fn next(&mut self) -> Result<Option<usize>, Error> {
        if self.running.is_some() { return Err(Error::Busy); }
        if N == 0 { return Ok(None); }
        for pass in 0..2 {
            for offset in 0..N {
                let id = (self.cursor + offset) % N;
                let s = &mut self.slots[id];
                if s.state == State::Ready && s.credit != 0 {
                    s.credit -= 1; s.state = State::Running;
                    self.cursor = (id + 1) % N; self.running = Some(id);
                    return Ok(Some(id));
                }
            }
            if pass == 0 {
                for s in &mut self.slots { if s.state == State::Ready { s.credit = s.weight; } }
            }
        }
        Ok(None)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Message { pub sender: usize, pub value: u64 }
pub struct Mailbox<const N: usize> { data: [Message; N], head: usize, len: usize }
impl<const N: usize> Mailbox<N> {
    pub const fn new() -> Self { Self { data: [Message { sender: 0, value: 0 }; N], head: 0, len: 0 } }
    pub fn len(&self) -> usize { self.len }
    pub fn send(&mut self, msg: Message) -> Result<(), Error> {
        if self.len == N { return Err(Error::Full); }
        self.data[(self.head + self.len) % N] = msg; self.len += 1; Ok(())
    }
    pub fn receive(&mut self) -> Result<Message, Error> {
        if self.len == 0 { return Err(Error::Empty); }
        let m = self.data[self.head]; self.head = (self.head + 1) % N; self.len -= 1; Ok(m)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn weighted_fairness() {
        let mut s=Scheduler::<3>::new();
        for (i,w) in [3,2,1].into_iter().enumerate(){s.create(i,w).unwrap();}
        let mut counts=[0;3];
        for _ in 0..120{let i=s.next().unwrap().unwrap();counts[i]+=1;s.finish_slice(State::Ready).unwrap();}
        assert_eq!(counts,[60,40,20]);
    }
    #[test] fn lifecycle() {
        let mut s=Scheduler::<2>::new();
        assert_eq!(s.next(),Ok(None));assert_eq!(s.create(2,1),Err(Error::Invalid));
        assert_eq!(s.create(0,0),Err(Error::Invalid));s.create(0,1).unwrap();
        assert_eq!(s.create(0,1),Err(Error::Busy));assert_eq!(s.next(),Ok(Some(0)));
        assert_eq!(s.next(),Err(Error::Busy));s.finish_slice(State::Blocked).unwrap();
        assert_eq!(s.next(),Ok(None));s.wake(0).unwrap();assert_eq!(s.next(),Ok(Some(0)));
        s.finish_slice(State::Exited).unwrap();assert_eq!(s.state(0),Some(State::Exited));
        assert_eq!(s.wake(0),Err(Error::Invalid));assert_eq!(s.next(),Ok(None));
    }
    #[test] fn mailbox_wrap() {
        let mut q=Mailbox::<2>::new();
        assert_eq!(q.receive(),Err(Error::Empty));
        for i in 1..=2{q.send(Message{sender:0,value:i}).unwrap();}
        assert_eq!(q.send(Message{sender:0,value:3}),Err(Error::Full));
        assert_eq!(q.receive().unwrap().value,1);q.send(Message{sender:0,value:3}).unwrap();
        assert_eq!(q.receive().unwrap().value,2);assert_eq!(q.receive().unwrap().value,3);
        assert_eq!(q.len(),0);
    }
}
