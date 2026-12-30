use std::{io::{Read}, net::{TcpListener, TcpStream}};

fn handle_client(mut stream: TcpStream) {
    let mut buffer = [0u8; 1024];
    let count = stream.read(&mut buffer).unwrap();

    let text = std::str::from_utf8(&buffer[..count]).unwrap();
    println!("{text}");
    println!("worker connection established");
}

fn main() {
    let listener = TcpListener::bind("127.0.0.1:8084").unwrap();
    for stream in listener.incoming() {
        handle_client(stream.unwrap());
    }
}
