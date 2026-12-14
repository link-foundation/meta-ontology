//! ```cargo
//! [dependencies]
//! serde = { version = "1", features = ["derive"] }
//! serde_json = "1"
//! ureq = "2"
//! ```
//!
//! Prove that only a 404 means an unpublished crates.io version.

include!("../scripts/crates-release-lookup.rs");

use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;

fn query(status: u16, body: &'static str) -> Result<Option<serde_json::Value>, String> {
    let server = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/version", server.local_addr().unwrap());
    let worker = std::thread::spawn(move || {
        let (mut client, _) = server.accept().unwrap();
        client
            .set_read_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        let mut reader = BufReader::new(&client);
        let mut line = String::new();
        while reader.read_line(&mut line).unwrap() > 0 && line != "\r\n" {
            line.clear();
        }
        write!(client,
            "HTTP/1.1 {status} Fixture\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len(),
        ).unwrap();
    });
    let result = lookup(&url);
    // The global test timeout also bounds a transport that never opens the socket.
    worker.join().unwrap();
    result
}

fn main() {
    assert_eq!(query(404, "{}").unwrap(), None);
    assert!(query(429, "{}").unwrap_err().contains("HTTP 429"));
    assert!(query(503, "{}").unwrap_err().contains("HTTP 503"));
    assert!(query(200, "not JSON")
        .unwrap_err()
        .contains("Invalid crates.io response"));
    assert_eq!(query(200, "{}"), Ok(Some(serde_json::json!({}))));
    println!("crates.io lookup distinguishes absence, service failure and valid metadata");
}
