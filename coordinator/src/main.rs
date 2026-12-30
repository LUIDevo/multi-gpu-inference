use std::io::{self, Read, Write};
use std::net::TcpListener;

fn write_message<W: Write>(writer: &mut W, value: f32) -> io::Result<()> {
    let mut message = [0u8; 5];
    message[0] = 4;
    message[1..].copy_from_slice(&value.to_le_bytes());
    writer.write_all(&message)
}

fn read_message<R: Read>(reader: &mut R) -> io::Result<f32> {
    let mut message = [0u8; 5];
    reader.read_exact(&mut message)?;
    if message[0] != 4 {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "expected 4-byte f32"));
    }
    Ok(f32::from_le_bytes(message[1..].try_into().unwrap()))
}

fn main() -> io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:8084")?;
    let (mut stream, address) = listener.accept()?;
    println!("Client connected: {address}");

    let request = read_message(&mut stream)?;
    println!("Received from client: {request}");

    write_message(&mut stream, 2.0)?;
    Ok(())
}
