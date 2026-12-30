use std::{io::{self, Read, Write}, net::{TcpListener, TcpStream}};

 fn create_message(message: &f32) -> [u8; 5] {
       let bytes = message.to_le_bytes();
       let mut response = [0u8; 5];

       response[0] = bytes.len() as u8;
       response[1..].copy_from_slice(&bytes);
       response
   }

fn main() -> io::Result<()> {
    let x:f32 = 2.0;
    let listener = TcpListener::bind("127.0.0.1:8084").unwrap();
    let (mut stream, address) = listener.accept()?;
    println!("Client connected: {address}");

    let mut buffer = [0u8; 1024];
    let count = stream.read(&mut buffer).unwrap();
    let text = std::str::from_utf8(&buffer[..count]).unwrap();
    println!("{text}");

    let response = create_message(&x);    

    stream.write_all(&response)?;
    Ok(())
}

    // let (mut stream, address) = listener.accept()?;
