use std::{io::{self, Read, Write}, net::{TcpListener, TcpStream}};

fn main() -> io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:8084").unwrap();
    let (mut stream, address) = listener.accept()?;
    println!("Client connected: {address}");
    stream.write_all(b"Hello from the coordinator")?;
    Ok(())
}
