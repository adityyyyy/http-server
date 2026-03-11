use std::io::Write;
use std::io::{BufRead, BufReader};
use std::net::TcpListener;

fn main() {
    println!("Logs from your program will appear here!");

    let listener = TcpListener::bind("127.0.0.1:4221").unwrap();

    for stream in listener.incoming() {
        match stream {
            Ok(mut stream) => {
                let mut headers = Vec::new();
                let mut content_length: usize = 0;
                let mut user_agent = String::new();
                let mut reader = BufReader::new(&stream);
                loop {
                    let mut line = String::new();
                    let _ = reader.read_line(&mut line);
                    if line == "\r\n" {
                        break;
                    }
                    if line.to_lowercase().starts_with("user-agent") {
                        user_agent = line["user-agent:".len()..].trim().to_string();
                    }
                    if line.to_lowercase().starts_with("content-length:") {
                        content_length = line["content-length:".len()..]
                            .trim()
                            .parse()
                            .unwrap_or_default();
                    }
                    line.pop();
                    line.pop();
                    headers.push(line);
                }
                if let Some(req) = headers.first() {
                    let mut iter = req.split_whitespace();
                    let path = iter.nth(1).unwrap_or("");
                    if let Some(echo_str) = path.strip_prefix("/echo/") {
                        let _ = write!(
                            stream,
                            "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\n\r\n{}",
                            echo_str.len(),
                            echo_str
                        );
                    } else if path == "/user-agent" {
                        let _ = write!(
                            stream,
                            "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\n\r\n{}",
                            user_agent.len(),
                            user_agent
                        );
                    } else if path == "/" {
                        let _ = write!(stream, "HTTP/1.1 200 OK\r\n\r\n");
                    } else {
                        let _ = write!(stream, "HTTP/1.1 404 Not Found\r\n\r\n");
                    }
                }
                println!("{}", content_length);
            }
            Err(e) => {
                println!("error: {}", e);
            }
        }
    }
}
