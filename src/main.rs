mod epoll;
mod poll;

use std::{
    io::{Read, Write},
    net::{TcpListener, TcpStream},
};

use crate::poll::{Interest, Poll, Token};

pub fn print_data<T: Read>(s: &mut T, buf: &mut [u8]) {
    loop {
        match s.read(buf) {
            Ok(0) => break,
            Ok(n) => println!("{}", String::from_utf8_lossy(&buf[..n])),
            Err(err) => match err.kind() {
                std::io::ErrorKind::Interrupted => continue,
                std::io::ErrorKind::WouldBlock => break,
                _ => panic!("Failed to read: {err}"),
            },
        }
    }
}

const CLIENT: Token = Token(1);
const SERVER: Token = Token(2);

fn main() {
    let mut poll = Poll::new().unwrap();
    let mut socket = TcpStream::connect("example.com:80").unwrap();
    let mut server = TcpListener::bind("localhost:3333").unwrap();
    socket.set_nonblocking(true).unwrap();
    server.set_nonblocking(true).unwrap();
    poll.add(&socket, CLIENT, Interest::READABLE).unwrap();
    poll.add(&server, SERVER, Interest::READABLE).unwrap();
    socket.write_all(b"GET / HTTP/1.1 \r\n\r\n").unwrap();
    let mut buf = [0u8; 1024];
    loop {
        let events = poll.poll().unwrap();
        println!("New events: {:?}", events);
        for event in &events {
            println!("Got new event");
            match event.token {
                CLIENT if event.is_readable => print_data(&mut socket, &mut buf),
                SERVER if event.is_readable => {
                    println!("New client conenction");
                    let (mut client_sock, addr) = server.accept().unwrap();
                    client_sock.write_all(b"Hello from the server\n").unwrap();
                }
                _ => {}
            }
        }
        println!("Got the data")
    }
}
