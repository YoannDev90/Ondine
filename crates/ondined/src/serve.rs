use ondine_proto::{encode_frame, Frame, FRAME_LEN};
use std::path::Path;
use std::sync::{Arc, Mutex};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream, UnixListener};
use tokio::sync::{broadcast, watch};

const MAX_REQUEST_BYTES: usize = 8192;

#[derive(Debug, Clone, Default)]
pub struct State {
    pub time: f64,
    pub rate_hz: f64,
    pub scene: Option<String>,
    pub bpm: Option<f64>,
    pub channels: [f32; 6],
    pub extras: [f32; 4],
}

impl State {
    pub fn absorb(&mut self, frame: &Frame) {
        self.time = frame.time;
        self.channels = frame.values;
        self.extras = frame.extras;
    }

    fn to_json(&self) -> String {
        let scene = match &self.scene {
            Some(name) => format!("\"{}\"", escape(name)),
            None => "null".to_string(),
        };
        let bpm = match self.bpm {
            Some(bpm) => format!("{bpm}"),
            None => "null".to_string(),
        };
        format!(
            "{{\"time\":{},\"rate_hz\":{},\"scene\":{},\"bpm\":{},\"channels\":{{\"energy\":{},\"reach\":{},\"phase\":{},\"spread\":{},\"tint\":{},\"glow\":{}}},\"sky\":{{\"moon_phase\":{},\"moon_height\":{},\"sun_height\":{},\"cloud\":{}}}}}",
            self.time,
            self.rate_hz,
            scene,
            bpm,
            self.channels[0],
            self.channels[1],
            self.channels[2],
            self.channels[3],
            self.channels[4],
            self.channels[5],
            self.extras[0],
            self.extras[1],
            self.extras[2],
            self.extras[3]
        )
    }
}

fn escape(text: &str) -> String {
    text.replace('\\', "\\\\").replace('"', "\\\"")
}

pub async fn serve_unix(
    path: &Path,
    frames: broadcast::Receiver<Frame>,
    shutdown: watch::Receiver<bool>,
) -> std::io::Result<()> {
    if path.exists() {
        let _ = std::fs::remove_file(path);
    }
    let listener = UnixListener::bind(path)?;
    serve_unix_on(listener, frames, shutdown).await
}

pub async fn serve_unix_on(
    listener: UnixListener,
    frames: broadcast::Receiver<Frame>,
    mut shutdown: watch::Receiver<bool>,
) -> std::io::Result<()> {
    loop {
        tokio::select! {
            changed = shutdown.changed() => {
                if changed.is_err() || *shutdown.borrow() {
                    break;
                }
            }
            accepted = listener.accept() => {
                let (stream, _addr) = accepted?;
                let client_frames = frames.resubscribe();
                tokio::spawn(stream_frames(stream, client_frames));
            }
        }
    }
    Ok(())
}

async fn stream_frames(mut stream: tokio::net::UnixStream, mut frames: broadcast::Receiver<Frame>) {
    let mut buffer = Vec::with_capacity(FRAME_LEN);
    loop {
        match frames.recv().await {
            Ok(frame) => {
                buffer.clear();
                encode_frame(&frame, &mut buffer);
                if stream.write_all(&buffer).await.is_err() {
                    return;
                }
            }
            Err(broadcast::error::RecvError::Lagged(_)) => continue,
            Err(broadcast::error::RecvError::Closed) => return,
        }
    }
}

pub async fn serve_http(
    port: u16,
    state: Arc<Mutex<State>>,
    shutdown: watch::Receiver<bool>,
) -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", port)).await?;
    serve_http_on(listener, state, shutdown).await
}

pub async fn serve_http_on(
    listener: TcpListener,
    state: Arc<Mutex<State>>,
    mut shutdown: watch::Receiver<bool>,
) -> std::io::Result<()> {
    loop {
        tokio::select! {
            changed = shutdown.changed() => {
                if changed.is_err() || *shutdown.borrow() {
                    break;
                }
            }
            accepted = listener.accept() => {
                let (stream, _addr) = accepted?;
                let state = Arc::clone(&state);
                tokio::spawn(handle_http(stream, state));
            }
        }
    }
    Ok(())
}

async fn handle_http(mut stream: TcpStream, state: Arc<Mutex<State>>) {
    let mut request = Vec::new();
    let mut chunk = [0u8; 1024];
    loop {
        let read = match stream.read(&mut chunk).await {
            Ok(0) => break,
            Ok(read) => read,
            Err(_) => return,
        };
        request.extend_from_slice(&chunk[..read]);
        if request.windows(4).any(|window| window == b"\r\n\r\n")
            || request.len() > MAX_REQUEST_BYTES
        {
            break;
        }
    }

    let path = request
        .split(|byte| *byte == b' ')
        .nth(1)
        .map(|bytes| String::from_utf8_lossy(bytes).to_string())
        .unwrap_or_default();

    let (status, content_type, body) = match path.as_str() {
        "/health" => ("200 OK", "text/plain", "ok".to_string()),
        "/state" => (
            "200 OK",
            "application/json",
            state.lock().expect("state lock").to_json(),
        ),
        _ => ("404 Not Found", "text/plain", "not found".to_string()),
    };

    let response = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let _ = stream.write_all(response.as_bytes()).await;
    let _ = stream.shutdown().await;
}
