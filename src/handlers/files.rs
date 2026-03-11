use std::fs;
use std::net::TcpStream;
use std::path::Path;

use crate::response::respond;

pub fn handle_get_file(stream: &mut &TcpStream, directory: &str, filename: &str, use_gzip: bool, close: bool) {
    let file_path = Path::new(directory).join(filename);
    match fs::read(&file_path) {
        Ok(contents) => {
            respond(stream, "200 OK", Some("application/octet-stream"), &contents, use_gzip, close);
        }
        Err(_) => {
            respond(stream, "404 Not Found", None, &[], false, close);
        }
    }
}

pub fn handle_post_file(stream: &mut &TcpStream, directory: &str, filename: &str, body: &[u8], close: bool) {
    let file_path = Path::new(directory).join(filename);
    match fs::write(&file_path, body) {
        Ok(_) => {
            respond(stream, "201 Created", None, &[], false, close);
        }
        Err(_) => {
            respond(stream, "500 Internal Server Error", None, &[], false, close);
        }
    }
}
