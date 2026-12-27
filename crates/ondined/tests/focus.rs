//! The focus service needs a real bus, so scripts/test-all.sh runs this under
//! `dbus-run-session`; the test skips when no session bus is available.

use ondined::focus::{serve, FocusState, BUS_NAME, INTERFACE, OBJECT_PATH};

#[test]
fn a_focus_call_pulses_once_and_records_the_window() {
    if std::env::var_os("DBUS_SESSION_BUS_ADDRESS").is_none() {
        eprintln!("skipping: no session bus (run under dbus-run-session)");
        return;
    }

    let state = FocusState::default();
    let connection = serve(state.clone()).expect("service on the bus");
    assert_eq!(state.window(), None, "no window reported yet");

    let client = zbus::blocking::Connection::session().expect("client connection");
    let player = zbus::blocking::Proxy::new(&client, BUS_NAME, OBJECT_PATH, INTERFACE).expect("proxy");

    let call = |app: &str, caption: &str| {
        player
            .call::<_, _, ()>("Focus", &(app, caption))
            .expect("Focus call");
    };

    call("firefox", "Mozilla Firefox");
    let window = state.window().expect("window recorded");
    assert_eq!(window.app_class, "firefox");
    assert_eq!(window.caption, "Mozilla Firefox");
    assert!(state.take_change(), "first change pulses");
    assert!(!state.take_change(), "the pulse is consumed once");

    call("org.kde.dolphin", "Dolphin");
    assert_eq!(
        state.window().map(|window| window.app_class),
        Some("org.kde.dolphin".to_string())
    );
    assert!(state.take_change(), "second change pulses");
    drop(connection);
}
