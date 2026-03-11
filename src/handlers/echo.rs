use std::net::TcpStream;

use crate::response::respond;

pub fn handle_echo(stream: &mut &TcpStream, echo_str: &str, use_gzip: bool, close: bool) {
    respond(stream, "200 OK", Some("text/plain"), echo_str.as_bytes(), use_gzip, close);
}
