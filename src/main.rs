use std::collections::HashMap;
use std::io::{Read, Write};
#[allow(unused_imports)]
use std::net::TcpListener;
use std::net::TcpStream;

#[derive(Debug)]
struct Response {
    status: String,
    headers: HashMap<String, String>,
    body: String,
}

impl Response {
    fn to_bytes(&self) -> Vec<u8> {
        let mut response = format!("{}\r\n", self.status);

        for (key, value) in &self.headers {
            response.push_str(&format!("{}: {}\r\n", key, value));
        }

        response.push_str("\r\n");
        response.push_str(&self.body);

        response.into_bytes()
    }
}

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

    // let response: &[u8] = if url == "/" {
    //     b"HTTP/1.1 200 OK\r\n\r\n"
    // } else if url.starts_with("/echo") {
    //     echo_endpoint(url).to_bytes()
    // } else {
    //     b"HTTP/1.1 404 Not Found\r\n\r\n"
    // };

    let response = echo_endpoint(url).to_bytes();

    stream.write_all(&response).unwrap();
}

fn echo_endpoint(url: String) -> Response {

    let path_parameter = url.split("/").collect::<Vec<&str>>().last().unwrap().to_string();
    let mut headers: HashMap<String, String> = HashMap::new();

    headers.insert("Content-Type".to_string(), "text/plain".to_string());
    headers.insert("Content-Length".to_string(),  path_parameter.len().to_string());

    let echo_response = Response {
        status: "HTTP/1.1 200 OK".to_string(),
        headers,
        body: String::from(path_parameter),
    };

    println!("{:?}", echo_response);

    echo_response
}