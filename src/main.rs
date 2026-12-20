use std::borrow::Cow;
use std::collections::HashMap;
use std::io::{Read, Write};
#[allow(unused_imports)]
use std::net::TcpListener;
use std::net::TcpStream;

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
        let mut response = format!("{}\r\n", self.status);

        for (key, value) in &self.headers {
            response.push_str(&format!("{}: {}\r\n", key, value));
        }

        response.push_str("\r\n");
        response.push_str(&self.body);

        response.into_bytes()
    }
}

impl Request {
    fn to_bytes(&self) -> Vec<u8> {
        let mut request = format!("{}", self.method);

        request.push_str(&format!("{}", &self.path));

        request.push_str("\r\n");

        for (key, value) in &self.headers {
            request.push_str(&format!("{}: {}\r\n", key, value));
        }

        request.push_str("\r\n");
        request.push_str(&self.body);

        request.into_bytes()
    }
}

fn main() {

    let listener = TcpListener::bind("127.0.0.1:4221").unwrap();

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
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

    let parsed_request = parse_request(request);

    let url_parts = parsed_request.path.split("/")
        .filter(|part| !part.is_empty())
        .collect::<Vec<&str>>();

    println!("url_parts: {:?}", url_parts);

    let response: Vec<u8>;

    if parsed_request.path == "/" {
        response = format!("HTTP/1.1 200 OK\r\n\r\n").as_bytes().to_vec();
    } else if url_parts[0] == "echo" {
        response = echo_endpoint(url_parts[1]).to_bytes();
    } else if url_parts[0] == "user-agent" {
        response = user_agent_endpoint(parsed_request.headers.get("user-agent")).to_bytes();
    } else {
        response = b"HTTP/1.1 404 Not Found\r\n\r\n".to_vec();
    }

    stream.write_all(&response).unwrap();
}

fn parse_request(request: Cow<str>) -> Request {
    let mut lines = request.lines();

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
        body: String::new()
    }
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