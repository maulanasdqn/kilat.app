use std::io::{Read, Write};
use std::net::TcpListener;

use super::*;

const PICTURE: &str = "HTTP/1.1 200 OK\r\ncontent-type: image/png\r\ncontent-length: 4\r\n\r\nabcd";

fn start_server(answers: Vec<String>) -> String {
    let server = TcpListener::bind("127.0.0.1:0").expect("A port is free.");
    let address = server.local_addr().expect("The server has an address.");
    std::thread::spawn(move || {
        for answer in answers {
            let (mut stream, _) = server.accept().expect("The client connects.");
            let mut request = [0_u8; 2048];
            let _ = stream.read(&mut request);
            let _ = stream.write_all(answer.as_bytes());
        }
    });
    format!("http://{address}/a.png")
}

fn build_source(has_local: bool) -> WebPictures {
    WebPictures::new(OpenWeb { has_local })
}

fn build_move(target: &str) -> String {
    format!("HTTP/1.1 302 Found\r\nlocation: {target}\r\ncontent-length: 0\r\nconnection: close\r\n\r\n")
}

#[tokio::test]
async fn fetch_moved_picture() {
    let url = start_server(vec![build_move("/b.png"), PICTURE.to_string()]);
    let found = build_source(true).fetch_picture(&url).await;
    let picture = found.expect("The picture downloads.");
    assert_eq!(picture.bytes, b"abcd");
    assert_eq!(picture.content_type, "image/png");
}

#[tokio::test]
async fn reject_endless_moves() {
    let moves = vec![build_move("/b.png"); MAX_HOPS + 1];
    let url = start_server(moves);
    assert!(build_source(true).fetch_picture(&url).await.is_err());
}

#[tokio::test]
async fn reject_private_picture() {
    let source = build_source(false);
    assert!(source.can_read("https://cdn.example/a.jpg"));
    for url in ["http://cdn.example/a.jpg", "data:image/png;base64,aa", "a"] {
        assert!(!source.can_read(url), "{url}");
    }
    for url in ["https://127.0.0.1/a.jpg", "http://10.0.0.7/a.jpg"] {
        assert!(source.fetch_picture(url).await.is_err(), "{url}");
    }
}
