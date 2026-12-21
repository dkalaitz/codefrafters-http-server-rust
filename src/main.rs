mod compress;

use std::borrow::Cow;
use std::collections::HashMap;
use std::io::{Read, Write};
#[allow(unused_imports)]
use std::net::TcpListener;
use std::net::TcpStream;
use std::thread;
use std::env;
use std::fs::File;
use std::fs;
use crate::compress::is_encoding_header_valid;

#[derive(Debug)]
struct Request {
    method: String,
    path: String,
    headers: HashMap<String, String>,
    body: String,
}

#[derive(Debug)]
struct Response {
    status: String,
    headers: HashMap<String, String>,
    body: String,
}

impl Response {
    fn to_bytes(&self) -> Vec<u8> {
        let mut headers = self.headers.clone();

        let body_bytes = if headers
            .get("Content-Encoding")
            .is_some_and(|encoding| encoding == "gzip")
        {
            match compress::gzip_compress(&self.body) {
                Ok(compressed) => compressed,
                Err(_) => {
                    headers.remove("Content-Encoding");
                    self.body.as_bytes().to_vec()
                }
            }
        } else {
            self.body.as_bytes().to_vec()
        };

        headers.insert(
            "Content-Length".to_string(),
            body_bytes.len().to_string(),
        );

        let mut response = format!("{}\r\n", self.status);

        for (key, value) in &headers {
            response.push_str(&format!("{}: {}\r\n", key, value));
        }

        response.push_str("\r\n");

        let mut response_bytes = response.into_bytes();

        response_bytes.extend_from_slice(&body_bytes);

        response_bytes
    }
}

fn main() {

    let listener = TcpListener::bind("127.0.0.1:4221").unwrap();

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                thread::spawn(move || {
                    handle_connection(stream);
                });
            }
            Err(e) => println!("Error: {}", e),
        }
    }
}

fn handle_connection(mut stream: TcpStream) {
    loop {
        let mut buffer = [0u8; 512];

        let bytes_read = match stream.read(&mut buffer) {
            Ok(0) => break,
            Ok(n) => n,
            Err(_) => break,
        };

        let request = String::from_utf8_lossy(&buffer[..bytes_read]);
        let parsed_request = parse_request(request);

        let url_parts: Vec<&str> = parsed_request.path
            .split('/')
            .filter(|part| !part.is_empty())
            .collect();

        let connection_close = parsed_request.headers
            .get("connection")
            .is_some_and(|value| value.eq_ignore_ascii_case("close"));

        let mut response = match url_parts.as_slice() {
            [] => Response {
                status: "HTTP/1.1 200 OK".to_string(),
                headers: HashMap::new(),
                body: String::new(),
            },

            ["echo", value] => {
                echo_endpoint(value, &parsed_request.headers)
            }

            ["user-agent"] => {
                user_agent_endpoint(
                    parsed_request.headers.get("user-agent")
                )
            }

            ["files", filename] => {
                if parsed_request.method == "POST" {
                    file_post_endpoint(filename, parsed_request.body)
                } else {
                    file_get_endpoint(filename)
                }
            }

            _ => Response {
                status: "HTTP/1.1 404 Not Found".to_string(),
                headers: HashMap::new(),
                body: String::new(),
            },
        };

        if connection_close {
            response.headers.insert(
                "Connection".to_string(),
                "close".to_string(),
            );
        }

        if stream.write_all(&response.to_bytes()).is_err() {
            break;
        }

        if connection_close {
            break;
        }
    }
}

fn parse_request(request: Cow<str>) -> Request {

    let (head, body) = request
        .split_once("\r\n\r\n")
        .unwrap_or((&request, ""));

    let mut lines = head.lines();

    let request_line = lines.next().unwrap();
    let mut parts = request_line.split_whitespace();

    let method = parts.next().unwrap().to_string();
    let path = parts.next().unwrap().to_string();

    let mut headers = HashMap::new();

    for line in lines {
        if line.is_empty() {
            break;
        }

        if let Some((key, value)) = line.split_once(':') {
            headers.insert(
                key.trim().to_ascii_lowercase(),
                value.trim().to_string(),
            );
        }
    }

    Request {
        method,
        path,
        headers,
        body: body.to_string(),
    }
}

fn echo_endpoint(path_parameter: &str, request_headers: &HashMap<String, String>) -> Response {

    let mut headers: HashMap<String, String> = HashMap::new();

    headers.insert("Content-Type".to_string(), "text/plain".to_string());
    if let Some(encoding) = request_headers.get("accept-encoding") {
        let encodings: Vec<&str> = encoding.split(",").collect();
        if let Some((key, value))
            = compress::get_content_encoding_header(encodings) {
            headers.insert(key, value);
        }
    }

    let body = String::from(path_parameter);

    let echo_response = Response {
        status: "HTTP/1.1 200 OK".to_string(),
        headers,
        body,
    };


    println!("{:?}", echo_response);

    echo_response
}

fn user_agent_endpoint(user_agent_header: Option<&String>) -> Response {

    let mut headers: HashMap<String, String> = HashMap::new();

    headers.insert("Content-Type".to_string(), "text/plain".to_string());
    headers.insert("Content-Length".to_string(), user_agent_header.unwrap().len().to_string());

    let response = Response {
        status: "HTTP/1.1 200 OK".to_string(),
        headers,
        body: String::from(user_agent_header.unwrap()),
    };

    response
}

fn file_get_endpoint(file: &str) -> Response {
    let args: Vec<String> = env::args().collect();
    let mut root_directory: String = String::new();

    if args.len() == 3 && args[1] == "--directory" {
        root_directory = args[2].clone();
    }

    let file_path = root_directory + "/" + file;

    let mut headers: HashMap<String, String> = HashMap::new();

    match fs::read(file_path) {
        Ok(file) => {
            headers.insert("Content-Type".to_string(), "application/octet-stream".to_string());
            headers.insert("Content-Length".to_string(), file.len().to_string());
             let response = Response {
                status: "HTTP/1.1 200 OK".to_string(),
                headers,
                body: String::from_utf8(file).unwrap(),
            };
            response
        }
        Err(e) => {
            let response = Response {
                status: "HTTP/1.1 404 Not Found\r\n\r\n".to_string(),
                headers,
                body: String::new()
            };
            response
        }
    }
}

fn file_post_endpoint(file: &str, body: String) -> Response {
    let args: Vec<String> = env::args().collect();
    let mut root_directory: String = String::new();

    if args.len() == 3 && args[1] == "--directory" {
        root_directory = args[2].clone();
    }

    let file_path = root_directory + "/" + file;

    let mut file = File::create(file_path).unwrap();

    file.write(body.as_bytes()).unwrap();

    let mut headers: HashMap<String, String> = HashMap::new();

    let response = Response {
        status: "HTTP/1.1 201 Created\r\n\r\n".to_string(),
        headers,
        body: String::new()
    };

    response

}