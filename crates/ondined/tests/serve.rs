use ondine_proto::{decode_frame, Frame, FRAME_LEN};
use ondined::serve::{serve_http_on, serve_unix_on, State};
use std::sync::{Arc, Mutex};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, UnixListener, UnixStream};
use tokio::sync::{broadcast, watch};

fn frame(time: f64) -> Frame {
    Frame {
        time,
        values: [0.1, 0.2, 0.3, 0.4, 0.5, 0.6],
        extras: [0.25, 0.5, 0.75, 0.125],
        ..Frame::default()
    }
}

fn socket_path(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("ondined-serve-{tag}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("ondine.sock");
    let _ = std::fs::remove_file(&path);
    path
}

#[tokio::test]
async fn unix_socket_streams_frames() {
    let path = socket_path("stream");
    let listener = UnixListener::bind(&path).unwrap();
    let (frames_tx, frames_rx) = broadcast::channel(32);
    let (shutdown_tx, shutdown_rx) = watch::channel(false);

    let server = tokio::spawn(serve_unix_on(listener, frames_rx, shutdown_rx));
    let mut client = UnixStream::connect(&path).await.unwrap();
    tokio::time::sleep(std::time::Duration::from_millis(50)).await;

    frames_tx.send(frame(1.0)).unwrap();
    frames_tx.send(frame(2.0)).unwrap();

    let mut buffer = vec![0u8; FRAME_LEN];
    client.read_exact(&mut buffer).await.unwrap();
    let first = decode_frame(&buffer).expect("decodes");
    assert!((first.time - 1.0).abs() < 1e-6, "{first:?}");

    client.read_exact(&mut buffer).await.unwrap();
    let second = decode_frame(&buffer).expect("decodes");
    assert!((second.time - 2.0).abs() < 1e-6, "{second:?}");

    shutdown_tx.send(true).unwrap();
    server.await.unwrap().unwrap();
    let _ = std::fs::remove_file(&path);
}

#[tokio::test]
async fn http_state_returns_json() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let state = Arc::new(Mutex::new(State {
        time: 4.5,
        rate_hz: 30.0,
        scene: Some("swirl".to_string()),
        bpm: Some(120.0),
        channels: [0.0, 0.0, 1.5, 0.0, 0.0, 0.0],
        extras: [0.25, 0.5, 0.75, 0.125],
    }));
    let (shutdown_tx, shutdown_rx) = watch::channel(false);

    let server = tokio::spawn(serve_http_on(listener, state, shutdown_rx));

    let mut client = tokio::net::TcpStream::connect(addr).await.unwrap();
    client
        .write_all(b"GET /state HTTP/1.1\r\nHost: localhost\r\n\r\n")
        .await
        .unwrap();
    let mut response = Vec::new();
    client.read_to_end(&mut response).await.unwrap();
    let response = String::from_utf8_lossy(&response);

    assert!(response.starts_with("HTTP/1.1 200"), "{response}");
    assert!(response.contains("application/json"), "{response}");
    assert!(response.contains("\"rate_hz\":30"), "{response}");
    assert!(response.contains("\"scene\":\"swirl\""), "{response}");
    assert!(response.contains("\"energy\":0"), "{response}");
    assert!(response.contains("\"phase\":1.5"), "{response}");
    assert!(
        response.contains("\"sky\":{\"moon_phase\":0.25"),
        "{response}"
    );
    assert!(response.contains("\"moon_height\":0.5"), "{response}");

    shutdown_tx.send(true).unwrap();
    server.await.unwrap().unwrap();
}

#[tokio::test]
async fn http_rejects_other_paths() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let state = Arc::new(Mutex::new(State::default()));
    let (shutdown_tx, shutdown_rx) = watch::channel(false);

    let server = tokio::spawn(serve_http_on(listener, state, shutdown_rx));

    let mut client = tokio::net::TcpStream::connect(addr).await.unwrap();
    client
        .write_all(b"GET /secrets HTTP/1.1\r\nHost: localhost\r\n\r\n")
        .await
        .unwrap();
    let mut response = Vec::new();
    client.read_to_end(&mut response).await.unwrap();
    let response = String::from_utf8_lossy(&response);
    assert!(response.starts_with("HTTP/1.1 404"), "{response}");

    shutdown_tx.send(true).unwrap();
    server.await.unwrap().unwrap();
}

#[tokio::test]
async fn http_health_is_plain_ok() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let state = Arc::new(Mutex::new(State::default()));
    let (shutdown_tx, shutdown_rx) = watch::channel(false);

    let server = tokio::spawn(serve_http_on(listener, state, shutdown_rx));

    let mut client = tokio::net::TcpStream::connect(addr).await.unwrap();
    client
        .write_all(b"GET /health HTTP/1.1\r\nHost: localhost\r\n\r\n")
        .await
        .unwrap();
    let mut response = Vec::new();
    client.read_to_end(&mut response).await.unwrap();
    let response = String::from_utf8_lossy(&response);
    assert!(response.starts_with("HTTP/1.1 200"), "{response}");
    assert!(response.ends_with("ok"), "{response}");

    shutdown_tx.send(true).unwrap();
    server.await.unwrap().unwrap();
}
