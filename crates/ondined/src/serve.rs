use ondine_proto::png::encode_rgba;
use ondine_proto::{encode_frame, Field, Frame, FRAME_LEN};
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
    pub extras: [f32; 5],
    /// The last solved fields, kept so the HTTP transport can hand them over
    /// as images: the socket carries them inside every frame.
    pub fronds: Option<Field>,
    pub water: Option<Field>,
    /// Counts the ticks that solved a field, so a client can ask for the
    /// images again instead of trusting its cache.
    pub revision: u64,
}

impl State {
    pub fn absorb(&mut self, frame: &Frame) {
        self.time = frame.time;
        self.channels = frame.values;
        self.extras = frame.extras;
        if frame.fronds.is_some() || frame.water.is_some() {
            self.revision = self.revision.wrapping_add(1);
        }
        self.fronds = frame.fronds.clone();
        self.water = frame.water.clone();
    }

    fn field_shape(field: &Option<Field>) -> String {
        match field {
            Some(field) => format!("{{\"width\":{},\"height\":{}}}", field.width, field.height),
            None => "null".to_string(),
        }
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
            "{{\"time\":{},\"rate_hz\":{},\"scene\":{},\"bpm\":{},\"channels\":{{\"energy\":{},\"reach\":{},\"phase\":{},\"spread\":{},\"tint\":{},\"glow\":{}}},\"sky\":{{\"moon_phase\":{},\"moon_height\":{},\"sun_height\":{},\"cloud\":{},\"palette\":{}}},\"fields\":{}}}",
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
            self.extras[3],
            self.extras[4],
            if self.fronds.is_none() && self.water.is_none() {
                "null".to_string()
            } else {
                format!(
                    "{{\"revision\":{},\"fronds\":{},\"water\":{}}}",
                    self.revision,
                    Self::field_shape(&self.fronds),
                    Self::field_shape(&self.water)
                )
            }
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

    // The query carries a cache-busting revision, so it is not part of the route.
    let path = request
        .split(|byte| *byte == b' ')
        .nth(1)
        .map(|bytes| String::from_utf8_lossy(bytes).to_string())
        .unwrap_or_default();
    let path = path.split('?').next().unwrap_or("").to_string();

    let (status, content_type, body): (&str, &str, Vec<u8>) = match path.as_str() {
        "/health" => ("200 OK", "text/plain", b"ok".to_vec()),
        "/state" => (
            "200 OK",
            "application/json",
            state.lock().expect("state lock").to_json().into_bytes(),
        ),
        "/fields/fronds.png" => field_png(&state, |state| state.fronds.as_ref()),
        "/fields/water.png" => field_png(&state, |state| state.water.as_ref()),
        _ => ("404 Not Found", "text/plain", b"not found".to_vec()),
    };

    let head = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(head.as_bytes()).await;
    let _ = stream.write_all(&body).await;
    let _ = stream.shutdown().await;
}

/// The field as a PNG, or a 404 when this scene solves nothing: an image with
/// no texels would be a lie the sampler cannot tell from a flat surface.
fn field_png(
    state: &Mutex<State>,
    pick: impl Fn(&State) -> Option<&Field>,
) -> (&'static str, &'static str, Vec<u8>) {
    let state = state.lock().expect("state lock");
    match pick(&state) {
        Some(field) => (
            "200 OK",
            "image/png",
            encode_rgba(field.width, field.height, &field.rgba),
        ),
        None => (
            "404 Not Found",
            "text/plain",
            b"no field this tick".to_vec(),
        ),
    }
}
