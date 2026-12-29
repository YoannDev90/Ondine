// Reports what only the compositor knows to ondined over D-Bus: the active
// window, which becomes a one-tick pulse of `focus.changed`, and the pointer,
// which becomes `pointer.x`, `pointer.y` and `pointer.active`.
//
// The pointer is only reported while the desktop itself has focus: with a window
// in front the cursor belongs to that window, and a wallpaper that kept following
// it would be watching the user type.

const BUS = "org.ondine.Signals";
const PATH = "/org/ondine/Signals";
const IFACE = "org.ondine.Signals";

// KWin emits cursorPosChanged on every motion, which can be far faster than the
// daemon's frame rate; one report per 40 ms is plenty and costs one D-Bus message
// each.
const POINTER_INTERVAL_MS = 40;

let lastPointerMs = 0;
let pointerActive = false;

function report(window) {
    if (!window) {
        return;
    }
    const appClass = window.resourceClass.toString();
    if (appClass === "") {
        return;
    }
    callDBus(BUS, PATH, IFACE, "Focus", appClass, window.caption);
}

// Cursor position in 0..1 across the whole desktop, so the daemon needs no idea
// of the screen layout.
function pointerFraction() {
    const size = workspace.workspaceSize;
    const width = Math.max(1, size.width);
    const height = Math.max(1, size.height);
    const pos = workspace.cursorPos;
    return [
        Math.min(1, Math.max(0, pos.x / width)),
        Math.min(1, Math.max(0, pos.y / height)),
    ];
}

function reportPointer(force) {
    const active = !workspace.activeWindow;
    if (!active) {
        // One message on the way out, then silence until the desktop is back.
        if (pointerActive) {
            pointerActive = false;
            callDBus(BUS, PATH, IFACE, "Pointer", 0, 0, false);
        }
        return;
    }
    const now = Date.now();
    if (!force && now - lastPointerMs < POINTER_INTERVAL_MS) {
        return;
    }
    lastPointerMs = now;
    pointerActive = true;
    const fraction = pointerFraction();
    callDBus(BUS, PATH, IFACE, "Pointer", fraction[0], fraction[1], true);
}

workspace.windowActivated.connect(function (window) {
    report(window);
    reportPointer(true);
});
workspace.cursorPosChanged.connect(function () {
    reportPointer(false);
});

report(workspace.activeWindow);
reportPointer(true);
