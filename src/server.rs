use std::io::BufReader;
use std::net::{TcpListener, TcpStream};
use std::time::Duration;

use crate::request::Request;
use crate::router;

const KEEP_ALIVE_TIMEOUT: Duration = Duration::from_secs(10);

pub fn start(address: &str, directory: String) {
    let listener = TcpListener::bind(address).unwrap();
    println!("Logs from your program will appear here!");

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

fn handle_connection(stream: TcpStream, directory: &str) {
    let _ = stream.set_read_timeout(Some(KEEP_ALIVE_TIMEOUT));
    let mut reader = BufReader::new(&stream);
    let mut stream_write = &stream;

    loop {
        let request = match Request::parse(&mut reader) {
            Some(req) => req,
            None => return,
        };

        let close = request.wants_close();
        router::route(&mut stream_write, &request, directory);

        if close {
            return;
        }
    }
}
