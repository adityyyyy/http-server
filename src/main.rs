mod handlers;
mod request;
mod response;
mod router;
mod server;

use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut directory = String::new();
    if let Some(i) = args.iter().position(|a| a == "--directory")
        && let Some(dir) = args.get(i + 1)
    {
        directory = dir.clone();
    }

    server::start("127.0.0.1:4221", directory);
}
