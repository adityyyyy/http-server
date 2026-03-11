use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read};
use std::net::TcpStream;

pub struct Request {
    pub method: String,
    pub path: String,
    pub headers: HashMap<String, String>,
    pub body: Vec<u8>,
}

impl Request {
    pub fn parse(reader: &mut BufReader<&TcpStream>) -> Option<Self> {
        let mut request_line = String::new();
        match reader.read_line(&mut request_line) {
            Ok(0) => return None,
            Err(_) => return None,
            _ => {}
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

        Some(Self {
            method,
            path,
            headers,
            body,
        })
    }

    pub fn accepts_gzip(&self) -> bool {
        self.headers
            .get("accept-encoding")
            .map(|v| v.split(',').any(|e| e.trim() == "gzip"))
            .unwrap_or(false)
    }

    pub fn wants_close(&self) -> bool {
        self.headers
            .get("connection")
            .map(|v| v.eq_ignore_ascii_case("close"))
            .unwrap_or(false)
    }
}
