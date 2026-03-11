use std::io::Write;
use std::net::TcpStream;

use flate2::write::GzEncoder;
use flate2::Compression;

pub fn respond(
    stream: &mut &TcpStream,
    status: &str,
    content_type: Option<&str>,
    body: &[u8],
    use_gzip: bool,
    close: bool,
) {
    let (final_body, encoding) = if use_gzip && !body.is_empty() {
        let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
        let _ = encoder.write_all(body);
        match encoder.finish() {
            Ok(compressed) => (compressed, Some("gzip")),
            Err(_) => (body.to_vec(), None),
        }
    } else {
        (body.to_vec(), None)
    };

    let mut response = format!("HTTP/1.1 {}\r\n", status);
    if let Some(ct) = content_type {
        response.push_str(&format!("Content-Type: {}\r\n", ct));
    }
    if let Some(enc) = encoding {
        response.push_str(&format!("Content-Encoding: {}\r\n", enc));
    }
    if content_type.is_some() {
        response.push_str(&format!("Content-Length: {}\r\n", final_body.len()));
    }
    if close {
        response.push_str("Connection: close\r\n");
    }
    response.push_str("\r\n");
    let _ = stream.write_all(response.as_bytes());
    if !final_body.is_empty() {
        let _ = stream.write_all(&final_body);
    }
}
