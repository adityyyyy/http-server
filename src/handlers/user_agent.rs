use std::collections::HashMap;
use std::net::TcpStream;

use crate::response::respond;

pub fn handle_user_agent(stream: &mut &TcpStream, headers: &HashMap<String, String>, use_gzip: bool, close: bool) {
    let user_agent = headers.get("user-agent").map(|s| s.as_str()).unwrap_or("");
    respond(stream, "200 OK", Some("text/plain"), user_agent.as_bytes(), use_gzip, close);
}
