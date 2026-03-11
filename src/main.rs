use std::collections::HashMap;
use std::env;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut directory = String::new();
    // Look for --directory flag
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

fn handle_connection(mut stream: TcpStream, directory: &str) {
    let mut reader = BufReader::new(&stream);
    let mut request_line = String::new();
    let _ = reader.read_line(&mut request_line);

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

    let path = request_line.split_whitespace().nth(1).unwrap_or("");
    if let Some(echo_str) = path.strip_prefix("/echo/") {
        let _ = write!(
            stream,
            "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\n\r\n{}",
            echo_str.len(),
            echo_str
        );
    } else if path == "/user-agent" {
        let user_agent = headers.get("user-agent").map(|s| s.as_str()).unwrap_or("");
        let _ = write!(
            stream,
            "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\n\r\n{}",
            user_agent.len(),
            user_agent
        );
    } else if let Some(filename) = path.strip_prefix("/files/") {
        let file_path = std::path::Path::new(&directory).join(filename);
        if let Ok(mut file) = File::open(&file_path) {
            let mut contents = String::new();
            let _ = file.read_to_string(&mut contents);
            let _ = write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Type: application/octet-stream\r\nContent-Length: {}\r\n\r\n{}",
                contents.len(),
                contents
            );
        } else {
            let _ = write!(stream, "HTTP/1.1 404 Not Found\r\n\r\n");
        }
    } else if path == "/" {
        let _ = write!(stream, "HTTP/1.1 200 OK\r\n\r\n");
    } else {
        let _ = write!(stream, "HTTP/1.1 404 Not Found\r\n\r\n");
    }
}
