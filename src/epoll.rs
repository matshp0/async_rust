use std::{
    io::Error,
    net::TcpStream,
    os::fd::{AsRawFd, FromRawFd, OwnedFd},
};

pub fn wait(fd: &OwnedFd, events: &mut [libc::epoll_event]) -> Result<usize, Error> {
    let n = unsafe { libc::epoll_wait(fd.as_raw_fd(), events.as_mut_ptr(), 128, -1) };
    if n < 0 {
        let err = Error::last_os_error();
        return Err(err);
    }
    Ok(n as usize)
}

pub fn add<T: AsRawFd>(fd: &OwnedFd, socket: &T, ev: &mut libc::epoll_event) -> Result<(), Error> {
    unsafe {
        let n = libc::epoll_ctl(fd.as_raw_fd(), libc::EPOLL_CTL_ADD, socket.as_raw_fd(), ev);
        if n < 0 {
            return Err(Error::last_os_error());
        }
    }
    Ok(())
}

pub fn create() -> Result<OwnedFd, Error> {
    unsafe {
        let fd = libc::epoll_create1(libc::EPOLL_CLOEXEC);
        if fd < 0 {
            return Err(Error::last_os_error());
        }
        Ok(OwnedFd::from_raw_fd(fd))
    }
}
