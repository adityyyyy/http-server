use std::io::Write;
use std::io::{BufRead, BufReader};
#[allow(unused_imports)]
use std::net::TcpListener;

fn main() {
    println!("Logs from your program will appear here!");

    let listener = TcpListener::bind("127.0.0.1:4221").unwrap();

    for stream in listener.incoming() {
        match stream {
            Ok(mut stream) => {
                let mut reader = BufReader::new(&stream);
                let mut req = String::new();
                let _ = reader.read_line(&mut req);
                let mut iter = req.split_whitespace();
                let path = iter.nth(1);
                match path {
                    Some("/") => {
                        let _ = write!(stream, "HTTP/1.1 200 OK\r\n\r\n");
                    }
                    _ => {
                        let _ = write!(stream, "HTTP/1.1 404 Not Found\r\n\r\n");
                    }
                }
            }
            Err(e) => {
                println!("error: {}", e);
            }
        }
    }
}
