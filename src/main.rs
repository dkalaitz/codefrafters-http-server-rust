use std::io::{Read, Write};
#[allow(unused_imports)]
use std::net::TcpListener;
use std::net::TcpStream;

fn main() {

    let listener = TcpListener::bind("127.0.0.1:4221").unwrap();

    let mut response = String::from("HTTP/1.1 200 OK\r\n\r\n");

    for stream in listener.incoming() {
        match stream {
            Ok(mut stream) => {
                println!("accepted new connection");
                handle_connection(stream);
            }
            Err(e) => {
                println!("error: {}", e);
            }
        }
    }
}

fn handle_connection(mut stream: TcpStream) {
    let mut buffer = [0u8; 512];

    let bytes_read = stream.read(&mut buffer).unwrap();

    let request = String::from_utf8_lossy(&buffer[..bytes_read]);

    let request_parts = request.trim().split(" ").collect::<Vec<&str>>();

    let url = String::from(request_parts[1]);

    println!("url: {}", url);

    let response: &[u8] = if url == "/index.html" {
        b"HTTP/1.1 200 OK\r\n\r\n"
    } else {
        b"HTTP/1.1 404 Not Found\r\n\r\n"
    };

    stream.write_all(response).unwrap();
}