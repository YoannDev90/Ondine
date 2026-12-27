//! MPRIS needs a real bus, so these tests run under `dbus-run-session` (see
//! `scripts/test-all.sh`) and skip when no session bus is available.

use ondine_signals::read_media_playing;
use std::sync::{Arc, Mutex};

struct FakePlayer {
    status: Arc<Mutex<String>>,
}

#[zbus::interface(name = "org.mpris.MediaPlayer2.Player")]
impl FakePlayer {
    #[zbus(property)]
    fn playback_status(&self) -> String {
        self.status.lock().expect("status").clone()
    }
}

fn have_bus() -> bool {
    std::env::var_os("DBUS_SESSION_BUS_ADDRESS").is_some()
}

#[test]
fn reports_playing_while_a_player_plays() {
    if !have_bus() {
        eprintln!("skipping: no session bus (run under dbus-run-session)");
        return;
    }

    let status = Arc::new(Mutex::new("Stopped".to_string()));
    let player = FakePlayer {
        status: Arc::clone(&status),
    };
    let _service = zbus::blocking::connection::Builder::session()
        .and_then(|builder| builder.name("org.mpris.MediaPlayer2.fake"))
        .and_then(|builder| builder.serve_at("/org/mpris/MediaPlayer2", player))
        .and_then(|builder| builder.build())
        .expect("fake player on the bus");

    assert_eq!(read_media_playing(), Some(0.0), "stopped player is silent");

    *status.lock().expect("status") = "Playing".to_string();
    assert_eq!(read_media_playing(), Some(1.0), "playing player is heard");

    *status.lock().expect("status") = "Paused".to_string();
    assert_eq!(read_media_playing(), Some(0.0), "paused player is silent");
}
