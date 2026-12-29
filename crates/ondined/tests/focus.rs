//! The focus service needs a real bus, so scripts/test-all.sh runs this under
//! `dbus-run-session`; the test skips when no session bus is available.

use ondined::focus::{serve, FocusState, BUS_NAME, INTERFACE, OBJECT_PATH};

#[test]
fn a_focus_call_pulses_once_and_records_the_window_and_the_pointer() {
    if std::env::var_os("DBUS_SESSION_BUS_ADDRESS").is_none() {
        eprintln!("skipping: no session bus (run under dbus-run-session)");
        return;
    }

    let state = FocusState::default();
    let connection = serve(state.clone()).expect("service on the bus");
    assert_eq!(state.window(), None, "no window reported yet");

    let client = zbus::blocking::Connection::session().expect("client connection");
    let player =
        zbus::blocking::Proxy::new(&client, BUS_NAME, OBJECT_PATH, INTERFACE).expect("proxy");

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
    // The pointer rides the same interface, and only moves while the desktop
    // has the focus.
    let pointer_call = |x: f64, y: f64, active: bool| {
        player
            .call::<_, _, ()>("Pointer", &(x, y, active))
            .expect("Pointer call");
    };
    pointer_call(0.25, 0.75, true);
    let pointer = state.pointer().expect("pointer recorded");
    assert_eq!((pointer.x, pointer.y), (0.25, 0.75));
    assert!(pointer.active);

    // Out of range values are clamped rather than trusted.
    pointer_call(1.5, -0.5, true);
    let pointer = state.pointer().expect("pointer recorded");
    assert_eq!((pointer.x, pointer.y), (1.0, 0.0));

    // A window took the focus: the position is kept, the flag clears, so the
    // scene sees the cursor freeze instead of jump.
    pointer_call(0.0, 0.0, false);
    let pointer = state.pointer().expect("pointer recorded");
    assert_eq!((pointer.x, pointer.y), (1.0, 0.0));
    assert!(!pointer.active);
    assert_eq!(
        player
            .get_property::<(f64, f64, bool)>("PointerPosition")
            .expect("PointerPosition property"),
        (1.0, 0.0, false)
    );
    drop(connection);
}
