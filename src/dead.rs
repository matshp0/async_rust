use libc::{self, EPOLL_CTL_ADD, EPOLLERR, EPOLLET, EPOLLHUP, EPOLLIN, EPOLLRDHUP, epoll_event};
use std::collections::HashMap;
use std::io::{ErrorKind, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::fd::AsRawFd;
use std::sync::{Arc, Mutex};
use std::thread;

pub fn create_connection(url: &str) -> TcpStream {
    let mut socket = TcpStream::connect(url).unwrap();
    socket.set_nonblocking(true).unwrap();
    socket
        .write_all(b"GET / HTTP/1.0\r\nHost: example.com\r\n\r\n")
        .unwrap();
    socket
}

fn main() {
    let listener = TcpListener::bind("0.0.0.0:9999").unwrap();
    let epfd = unsafe { libc::epoll_create1(libc::EPOLL_CLOEXEC) };
    let mut events: [libc::epoll_event; 128] = unsafe { std::mem::zeroed() };
    let sockets_map: Arc<Mutex<HashMap<u64, TcpStream>>> = Arc::new(Mutex::new(HashMap::new()));

    let outgoing_socket = create_connection("example.com:80");

    let map_for_thread = Arc::clone(&sockets_map);
    thread::spawn(move || {
        loop {
            let n = epoll_wait(epfd, &mut events).unwrap();
            proccess_events(&map_for_thread, &events, n);
        }
    });

    let mut token = 1;

    epoll_register(epfd, token, outgoing_socket.as_raw_fd());
    sockets_map.lock().unwrap().insert(token, outgoing_socket);
    token += 1;

    loop {
        match listener.accept() {
            Ok((_socket, addr)) => {
                _socket.set_nonblocking(true).unwrap();
                let raw = _socket.as_raw_fd();
                sockets_map.lock().unwrap().insert(token, _socket);
                epoll_register(epfd, token, raw);
                token += 1;
                println!("new client: {addr:?}")
            }
            Err(e) => println!("couldn't get client: {e:?}"),
        }
    }
}

pub fn proccess_events(
    socket_map: &Arc<Mutex<HashMap<u64, TcpStream>>>,
    events: &[epoll_event],
    events_cnt: usize,
) {
    for event in events.iter().take(events_cnt) {
        let token = event.u64;
        let e_events = event.events;

        let mut guard = socket_map.lock().unwrap();
        let mut s = guard.get(&token).unwrap();
        let mut buf = [0u8; 1024];
        println!("Event: {}", e_events);
        println!("u64: {}", token);
        let mut closed = e_events & (EPOLLRDHUP | EPOLLHUP | EPOLLERR) as u32 != 0;
        loop {
            match s.read(&mut buf) {
                Ok(0) => {
                    closed = true;
                    break;
                }
                Ok(n) => println!("Data: {}", String::from_utf8_lossy(&buf[..n])),
                Err(e) if e.kind() == ErrorKind::WouldBlock => break,
                Err(e) if e.kind() == ErrorKind::Interrupted => continue,
                Err(e) => {
                    println!("read error: {e}");
                    closed = true;
                    break;
                }
            }
        }

        if closed {
            println!("Removing socket from memory");
            guard.remove(&token);
        }
    }
}
