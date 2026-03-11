use std::collections::HashMap;
use std::env;
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut directory = String::new();
    if let Some(i) = args.iter().position(|a| a == "--directory")
        && let Some(dir) = args.get(i + 1)
    {
        directory = dir.clone();
    }
    println!("Logs from your program will appear here!");

    let listener = TcpListener::bind("127.0.0.1:4221").unwrap();

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                let dir = directory.clone();
                std::thread::spawn(move || {
                    handle_connection(stream, &dir);
                });
            }
            Err(e) => {
                println!("error: {}", e);
            }
        }
    }
}

struct Request {
    method: String,
    path: String,
    headers: HashMap<String, String>,
    body: Vec<u8>,
}

fn parse_request(stream: &TcpStream) -> Option<Request> {
    let mut reader = BufReader::new(stream);
    let mut request_line = String::new();
    if reader.read_line(&mut request_line).ok()? == 0 {
        return None;
    }

    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("").to_string();
    let path = parts.next().unwrap_or("").to_string();

    let mut headers = HashMap::new();
    loop {
        let mut line = String::new();
        let _ = reader.read_line(&mut line);
        if line == "\r\n" {
            break;
        }
        if let Some((key, value)) = line.split_once(':') {
            headers.insert(key.trim().to_lowercase(), value.trim().to_string());
        }
    }

    let content_length: usize = headers
        .get("content-length")
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);

    let mut body = vec![0u8; content_length];
    if content_length > 0 {
        let _ = reader.read_exact(&mut body);
    }

    Some(Request {
        method,
        path,
        headers,
        body,
    })
}

fn respond(stream: &mut TcpStream, status: &str, content_type: Option<&str>, body: &[u8]) {
    let mut response = format!("HTTP/1.1 {}\r\n", status);
    if let Some(ct) = content_type {
        response.push_str(&format!("Content-Type: {}\r\n", ct));
        response.push_str(&format!("Content-Length: {}\r\n", body.len()));
    }
    response.push_str("\r\n");
    let _ = stream.write_all(response.as_bytes());
    if !body.is_empty() {
        let _ = stream.write_all(body);
    }
}

fn handle_echo(stream: &mut TcpStream, echo_str: &str) {
    respond(stream, "200 OK", Some("text/plain"), echo_str.as_bytes());
}

fn handle_user_agent(stream: &mut TcpStream, headers: &HashMap<String, String>) {
    let user_agent = headers.get("user-agent").map(|s| s.as_str()).unwrap_or("");
    respond(stream, "200 OK", Some("text/plain"), user_agent.as_bytes());
}

fn handle_get_file(stream: &mut TcpStream, directory: &str, filename: &str) {
    let file_path = Path::new(directory).join(filename);
    match fs::read(&file_path) {
        Ok(contents) => {
            respond(stream, "200 OK", Some("application/octet-stream"), &contents);
        }
        Err(_) => {
            respond(stream, "404 Not Found", None, &[]);
        }
    }
}

fn handle_post_file(stream: &mut TcpStream, directory: &str, filename: &str, body: &[u8]) {
    let file_path = Path::new(directory).join(filename);
    match fs::write(&file_path, body) {
        Ok(_) => {
            respond(stream, "201 Created", None, &[]);
        }
        Err(_) => {
            respond(stream, "500 Internal Server Error", None, &[]);
        }
    }
}

fn handle_connection(mut stream: TcpStream, directory: &str) {
    let request = match parse_request(&stream) {
        Some(req) => req,
        None => return,
    };

    if let Some(echo_str) = request.path.strip_prefix("/echo/") {
        handle_echo(&mut stream, echo_str);
    } else if request.path == "/user-agent" {
        handle_user_agent(&mut stream, &request.headers);
    } else if let Some(filename) = request.path.strip_prefix("/files/") {
        match request.method.as_str() {
            "GET" => handle_get_file(&mut stream, directory, filename),
            "POST" => handle_post_file(&mut stream, directory, filename, &request.body),
            _ => respond(&mut stream, "405 Method Not Allowed", None, &[]),
        }
    } else if request.path == "/" {
        respond(&mut stream, "200 OK", None, &[]);
    } else {
        respond(&mut stream, "404 Not Found", None, &[]);
    }
}
