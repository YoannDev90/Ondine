//! What only the compositor knows: which window is focused, and where the
//! pointer is while the desktop itself has focus. The bundled KWin script calls
//! these D-Bus methods; the daemon turns the window changes into a one-tick pulse
//! and keeps the pointer for the sampler.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

pub const BUS_NAME: &str = "org.ondine.Signals";
pub const OBJECT_PATH: &str = "/org/ondine/Signals";
pub const INTERFACE: &str = "org.ondine.Signals";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Window {
    pub app_class: String,
    pub caption: String,
}

/// Where the pointer is, as last reported while the desktop had focus.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pointer {
    pub x: f64,
    pub y: f64,
    pub active: bool,
}

#[derive(Clone, Default)]
pub struct FocusState {
    pending: Arc<AtomicBool>,
    window: Arc<Mutex<Option<Window>>>,
    pointer: Arc<Mutex<Option<Pointer>>>,
}

impl FocusState {
    /// `true` exactly once per reported change.
    pub fn take_change(&self) -> bool {
        self.pending.swap(false, Ordering::SeqCst)
    }

    pub fn window(&self) -> Option<Window> {
        self.window.lock().ok().and_then(|window| window.clone())
    }

    /// The last pointer reading, or `None` before the script ever reported one.
    pub fn pointer(&self) -> Option<Pointer> {
        self.pointer.lock().ok().and_then(|pointer| *pointer)
    }

    /// A report while the desktop has focus moves the pointer; a report with
    /// `active == false` only clears the flag, so the position the scene last saw
    /// is kept and nothing jumps when a window opens.
    pub fn report_pointer(&self, x: f64, y: f64, active: bool) {
        if let Ok(mut pointer) = self.pointer.lock() {
            let previous = pointer.unwrap_or(Pointer {
                x: 0.0,
                y: 0.0,
                active: false,
            });
            *pointer = Some(if active {
                Pointer {
                    x: x.clamp(0.0, 1.0),
                    y: y.clamp(0.0, 1.0),
                    active: true,
                }
            } else {
                Pointer {
                    active: false,
                    ..previous
                }
            });
        }
    }
}

pub struct FocusService {
    state: FocusState,
}

#[zbus::interface(name = "org.ondine.Signals")]
impl FocusService {
    /// Called by the KWin script as `Focus(resourceClass, caption)`.
    fn focus(&self, app_class: String, caption: String) {
        if let Ok(mut window) = self.state.window.lock() {
            *window = Some(Window { app_class, caption });
        }
        self.state.pending.store(true, Ordering::SeqCst);
    }

    /// Called by the KWin script as `Pointer(x, y, active)`, at most about
    /// thirty times a second, and once with `active = false` when a window takes
    /// the focus.
    fn pointer(&self, x: f64, y: f64, active: bool) {
        self.state.report_pointer(x, y, active);
    }

    #[zbus(property)]
    fn active_window(&self) -> String {
        self.state
            .window()
            .map(|window| window.app_class)
            .unwrap_or_default()
    }

    /// `(x, y, active)`, so `ondine signals` can show the pointer it cannot
    /// sample itself.
    #[zbus(property)]
    fn pointer_position(&self) -> (f64, f64, bool) {
        self.state
            .pointer()
            .map(|pointer| (pointer.x, pointer.y, pointer.active))
            .unwrap_or((0.0, 0.0, false))
    }
}

/// Owns the bus name. The connection must outlive the call: dropping it closes
/// the socket and the name leaves the bus.
pub fn serve(state: FocusState) -> Result<zbus::blocking::Connection, zbus::Error> {
    zbus::blocking::connection::Builder::session()?
        .name(BUS_NAME)?
        .serve_at(OBJECT_PATH, FocusService { state })?
        .build()
}

/// Serves on a thread of its own: zbus dispatches the blocking connection there,
/// and the daemon loop must never wait on the session bus.
pub fn spawn(state: FocusState) -> std::thread::JoinHandle<()> {
    std::thread::spawn(move || match serve(state) {
        Ok(connection) => {
            let _connection = connection;
            loop {
                std::thread::park();
            }
        }
        Err(error) => eprintln!("ondined: focus service unavailable: {error}"),
    })
}
