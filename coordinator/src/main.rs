use std::{io::{self, Read, Write}, net::{TcpListener, TcpStream}};

fn main() -> io::Result<()> {
    let x:f32 = 2.0;
    let listener = TcpListener::bind("127.0.0.1:8084").unwrap();
    let (mut stream, address) = listener.accept()?;
    println!("Client connected: {address}");
    stream.write_all(&x.to_le_bytes())?;
    Ok(())
}

    // let (mut stream, address) = listener.accept()?;
    // let mut buffer = [0u8; 1024];
    // let count = stream.read(&mut buffer).unwrap();
    // let text = std::str::from_utf8(&buffer[..count]).unwrap();
    // println!("{text}");
