//! Active-window signal: the bundled KWin script calls a D-Bus method each time
//! the focused window changes, and the daemon turns that into a one-tick pulse.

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

#[derive(Clone, Default)]
pub struct FocusState {
    pending: Arc<AtomicBool>,
    window: Arc<Mutex<Option<Window>>>,
}

impl FocusState {
    /// `true` exactly once per reported change.
    pub fn take_change(&self) -> bool {
        self.pending.swap(false, Ordering::SeqCst)
    }

    pub fn window(&self) -> Option<Window> {
        self.window.lock().ok().and_then(|window| window.clone())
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

    #[zbus(property)]
    fn active_window(&self) -> String {
        self.state
            .window()
            .map(|window| window.app_class)
            .unwrap_or_default()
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
