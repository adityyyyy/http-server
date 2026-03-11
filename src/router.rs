use std::net::TcpStream;

use crate::handlers;
use crate::request::Request;
use crate::response::respond;

pub fn route(stream: &mut &TcpStream, request: &Request, directory: &str) {
    let use_gzip = request.accepts_gzip();

    if let Some(echo_str) = request.path.strip_prefix("/echo/") {
        handlers::handle_echo(stream, echo_str, use_gzip);
    } else if request.path == "/user-agent" {
        handlers::handle_user_agent(stream, &request.headers, use_gzip);
    } else if let Some(filename) = request.path.strip_prefix("/files/") {
        match request.method.as_str() {
            "GET" => handlers::handle_get_file(stream, directory, filename, use_gzip),
            "POST" => handlers::handle_post_file(stream, directory, filename, &request.body),
            _ => respond(stream, "405 Method Not Allowed", None, &[], false),
        }
    } else if request.path == "/" {
        respond(stream, "200 OK", None, &[], false);
    } else {
        respond(stream, "404 Not Found", None, &[], false);
    }
}
