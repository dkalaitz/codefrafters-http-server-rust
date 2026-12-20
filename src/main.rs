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

    let url_parts = url.split("/")
        .filter(|part| !part.is_empty())
        .collect::<Vec<&str>>();

    println!("url_parts: {:?}", url_parts);

    let response: Vec<u8>;

    if url == "/" {
        response = format!("HTTP/1.1 200 OK\r\n\r\n").as_bytes().to_vec();
    } else if url_parts[1] == "echo" {
        response = echo_endpoint(url_parts[2]).to_bytes();
    } else {
        response = b"HTTP/1.1 404 Not Found\r\n\r\n".to_vec();
    }

    stream.write_all(&response).unwrap();
}

fn echo_endpoint(path_parameter: &str) -> Response {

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