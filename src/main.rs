use std::net::{TcpListener, TcpStream};
use std::io::{Read, Write};
use std::time::{SystemTime, UNIX_EPOCH};

fn handle_client(mut stream: TcpStream) {
    let mut buffer = [0; 512];
    if let Ok(_) = stream.read(&mut buffer) {
        // Only respond to GET /
        let request = String::from_utf8_lossy(&buffer);
        if request.starts_with("GET /time") {
            let now = SystemTime::now().duration_since(UNIX_EPOCH)
                .unwrap()
                .as_secs();

            let body = format!(r#"{{"epoch":{}}}"#, now);
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
                body.len(),
                body
            );
            let _ = stream.write_all(response.as_bytes());
        }
    }
}

fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("0.0.0.0:8080")?;
    println!("Listening on 0.0.0.0:8080");

    for stream in listener.incoming() {
        if let Ok(stream) = stream {
            handle_client(stream);
        }
    }

    Ok(())
}

