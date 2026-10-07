use std::io::Error;
use std::num::NonZeroI32;
use std::ops::{BitAnd, BitOr};
use std::os::fd::{AsRawFd, OwnedFd};
use std::os::raw::c_int;

use libc::{EPOLLERR, EPOLLET, EPOLLHUP, EPOLLIN, EPOLLOUT, EPOLLRDHUP};

use crate::epoll;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Event {
    pub token: Token,
    pub is_writable: bool,
    pub is_readable: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Interest(NonZeroI32);

impl Interest {
    pub const READABLE: Interest = Interest(NonZeroI32::new(EPOLLIN).unwrap());
    pub const WRITABLE: Interest = Interest(NonZeroI32::new(EPOLLOUT).unwrap());
}

impl BitOr for Interest {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self::Output {
        Interest(NonZeroI32::new(self.0.get() | rhs.0.get()).unwrap())
    }
}

impl BitAnd for Interest {
    type Output = Self;

    fn bitand(self, rhs: Self) -> Self::Output {
        Interest(NonZeroI32::new(self.0.get() & rhs.0.get()).unwrap())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Token(pub u64);

pub struct Poll {
    fd: OwnedFd,
    events: [libc::epoll_event; 128],
}

impl Poll {
    pub fn new() -> Result<Self, Error> {
        let events: [libc::epoll_event; 128] = unsafe { std::mem::zeroed() };

        Ok(Poll {
            fd: epoll::create()?,
            events,
        })
    }

    pub fn add<T: AsRawFd>(
        &mut self,
        socket: &T,
        token: Token,
        interest: Interest,
    ) -> Result<(), std::io::Error> {
        let mask: c_int = EPOLLRDHUP | EPOLLERR | EPOLLHUP | EPOLLET | interest.0.get();
        let mut ev = libc::epoll_event {
            events: (mask) as u32,
            u64: token.0,
        };

        epoll::add(&self.fd, socket, &mut ev)?;

        Ok(())
    }

    pub fn poll(&mut self) -> Result<Vec<Event>, Error> {
        let n = epoll::wait(&self.fd, &mut self.events)?;
        let mut events: Vec<Event> = Vec::with_capacity(n);
        for event in self.events.iter().take(n) {
            let id = event.u64;
            let e_events = event.events as i32;
            let new_event = Event {
                token: Token(id),
                is_writable: e_events & EPOLLOUT != 0,
                is_readable: e_events & EPOLLIN != 0,
            };
            events.push(new_event);
        }

        Ok(events)
    }
}
