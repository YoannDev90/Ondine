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
        extras: [0.25, 0.5, 0.75, 0.125, 0.5],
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
        extras: [0.25, 0.5, 0.75, 0.125, 0.5],
        ..State::default()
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
    assert!(response.contains("\"palette\":0.5"), "{response}");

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

fn field_frame(time: f64) -> Frame {
    Frame {
        time,
        values: [0.1; 6],
        extras: [0.0; 5],
        fronds: Some(ondine_proto::Field::new(
            3,
            2,
            vec![
                1, 2, 3, 255, 4, 5, 6, 255, 7, 8, 9, 255, 10, 11, 12, 255, 13, 14, 15, 255, 16, 17,
                18, 255,
            ],
        )),
        water: Some(ondine_proto::Field::new(
            2,
            1,
            vec![20, 21, 22, 255, 23, 24, 25, 255],
        )),
    }
}

async fn get(state: Arc<Mutex<State>>, path: &str) -> Vec<u8> {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let (shutdown_tx, shutdown_rx) = watch::channel(false);
    let server = tokio::spawn(serve_http_on(listener, state, shutdown_rx));

    let mut client = tokio::net::TcpStream::connect(addr).await.unwrap();
    client
        .write_all(format!("GET {path} HTTP/1.1\r\nHost: localhost\r\n\r\n").as_bytes())
        .await
        .unwrap();
    let mut response = Vec::new();
    client.read_to_end(&mut response).await.unwrap();

    shutdown_tx.send(true).unwrap();
    server.await.unwrap().unwrap();
    response
}

#[tokio::test]
async fn http_state_carries_the_fields_and_their_revision() {
    let mut state = State::default();
    state.absorb(&field_frame(1.0));
    state.absorb(&field_frame(2.0));
    let response =
        String::from_utf8_lossy(&get(Arc::new(Mutex::new(state)), "/state").await).to_string();
    assert!(
        response.contains("\"fields\":{\"revision\":2,\"fronds\":{\"width\":3,\"height\":2},\"water\":{\"width\":2,\"height\":1}}"),
        "{response}"
    );
}

#[tokio::test]
async fn http_state_says_null_when_nothing_is_solved() {
    let response =
        String::from_utf8_lossy(&get(Arc::new(Mutex::new(State::default())), "/state").await)
            .to_string();
    assert!(response.contains("\"fields\":null"), "{response}");
}

#[tokio::test]
async fn http_serves_the_frond_field_as_a_png() {
    let mut state = State::default();
    state.absorb(&field_frame(1.0));
    let response = get(Arc::new(Mutex::new(state)), "/fields/fronds.png").await;
    let split = response
        .windows(4)
        .position(|window| window == b"\r\n\r\n")
        .expect("headers end");
    let head = String::from_utf8_lossy(&response[..split]).to_string();
    assert!(head.starts_with("HTTP/1.1 200"), "{head}");
    assert!(head.contains("image/png"), "{head}");
    assert_eq!(&response[split + 4..split + 12], b"\x89PNG\r\n\x1a\n");
}

#[tokio::test]
async fn http_serves_the_water_field_as_a_png() {
    let mut state = State::default();
    state.absorb(&field_frame(1.0));
    let response = get(Arc::new(Mutex::new(state)), "/fields/water.png").await;
    let split = response
        .windows(4)
        .position(|window| window == b"\r\n\r\n")
        .expect("headers end");
    let head = String::from_utf8_lossy(&response[..split]).to_string();
    assert!(head.starts_with("HTTP/1.1 200"), "{head}");
    assert!(head.contains("image/png"), "{head}");
}

#[tokio::test]
async fn http_refuses_a_field_the_scene_does_not_solve() {
    let response = get(Arc::new(Mutex::new(State::default())), "/fields/fronds.png").await;
    let head = String::from_utf8_lossy(&response[..response.len().min(40)]).to_string();
    assert!(head.starts_with("HTTP/1.1 404"), "{head}");
}

#[tokio::test]
async fn http_ignores_the_cache_busting_query() {
    let mut state = State::default();
    state.absorb(&field_frame(1.0));
    let response = get(Arc::new(Mutex::new(state)), "/fields/fronds.png?r=7").await;
    let head = String::from_utf8_lossy(&response[..response.len().min(40)]).to_string();
    assert!(head.starts_with("HTTP/1.1 200"), "{head}");
}
