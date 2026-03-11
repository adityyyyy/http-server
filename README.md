# HTTP Server (Rust)

A lightweight HTTP/1.1 server built from scratch in Rust using only the standard library and `flate2` for gzip compression.

## Features

- **Routing** — `/`, `/echo/{str}`, `/user-agent`, `/files/{filename}`
- **GET & POST** — Serve and upload files
- **Gzip compression** — Responds with `Content-Encoding: gzip` when the client sends `Accept-Encoding: gzip`
- **Keep-alive** — Persistent connections with configurable timeout; honors `Connection: close`
- **Concurrency** — Each connection handled in its own thread

## Project Structure

```
src/
├── main.rs           # Entry point, CLI arg parsing
├── server.rs         # TCP listener, thread spawning, connection loop
├── request.rs        # Request parsing (method, path, headers, body)
├── response.rs       # Response builder with gzip support
├── router.rs         # Routes requests to handlers
└── handlers/
    ├── mod.rs        # Handler re-exports
    ├── echo.rs       # GET /echo/{str}
    ├── files.rs      # GET/POST /files/{filename}
    └── user_agent.rs # GET /user-agent
```

## Usage

```bash
cargo run
```

With a file directory:

```bash
cargo run -- --directory /tmp/files
```

## Testing

```bash
# Basic request
curl -v http://127.0.0.1:4221/

# Echo
curl -v http://127.0.0.1:4221/echo/hello

# User-Agent
curl -v http://127.0.0.1:4221/user-agent

# Gzip
curl -v -H "Accept-Encoding: gzip" http://127.0.0.1:4221/echo/hello | gunzip

# File upload
curl -v -X POST -d "file contents" http://127.0.0.1:4221/files/test.txt

# File download
curl -v http://127.0.0.1:4221/files/test.txt

# Concurrent requests
for i in {1..10}; do curl -s http://127.0.0.1:4221/echo/req-$i & done; wait
```

## Roadmap

### Short-term

- [ ] **Request validation** — reject malformed requests, enforce max header size/count to prevent abuse
- [ ] **Logging** — structured request logging (method, path, status, response time) instead of just `println!`
- [ ] **MIME type detection** — return proper `Content-Type` for files based on extension (`.html`, `.json`, `.css`, etc.) instead of always `application/octet-stream`
- [ ] **404 / error pages** — return an HTML body on errors instead of empty responses

### Medium-term

- [ ] **Thread pool** — replace unbounded `thread::spawn` with a fixed thread pool to prevent resource exhaustion under load
- [ ] **Static file serving** — serve an entire directory tree with index files, directory listing, and range requests
- [ ] **Chunked transfer encoding** — support `Transfer-Encoding: chunked` for streaming responses
- [ ] **Query string parsing** — parse `?key=value&...` from the URL and make it available in `Request`
- [ ] **Middleware pattern** — add a layer for cross-cutting concerns (logging, auth, CORS headers) without modifying each handler

### Longer-term

- [ ] **Async I/O** — replace threads with `mio` or `tokio` for higher concurrency with less overhead
- [ ] **TLS support** — add HTTPS via `rustls`
- [ ] **Configuration file** — load routes, ports, directories, timeouts from a TOML/YAML config
- [ ] **WebSocket support** — handle upgrade requests for real-time communication
- [ ] **HTTP/2** — binary framing, multiplexing, header compression

### Learning-oriented

- [ ] **Write integration tests** — spin up the server in a test, make real HTTP requests, assert responses
- [ ] **Benchmarking** — use `wrk` or `ab` to measure requests/sec, compare thread-per-connection vs thread pool vs async
