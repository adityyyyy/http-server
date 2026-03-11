use std::fs;
use std::net::TcpStream;
use std::path::Path;

use crate::response::respond;

pub fn handle_get_file(stream: &mut &TcpStream, directory: &str, filename: &str, use_gzip: bool) {
    let file_path = Path::new(directory).join(filename);
    match fs::read(&file_path) {
        Ok(contents) => {
            respond(stream, "200 OK", Some("application/octet-stream"), &contents, use_gzip);
        }
        Err(_) => {
            respond(stream, "404 Not Found", None, &[], false);
        }
    }
}

pub fn handle_post_file(stream: &mut &TcpStream, directory: &str, filename: &str, body: &[u8]) {
    let file_path = Path::new(directory).join(filename);
    match fs::write(&file_path, body) {
        Ok(_) => {
            respond(stream, "201 Created", None, &[], false);
        }
        Err(_) => {
            respond(stream, "500 Internal Server Error", None, &[], false);
        }
    }
}
