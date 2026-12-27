// Reports the active window to ondined over D-Bus, which turns each change into
// a one-tick pulse of the `focus.changed` signal.

const BUS = "org.ondine.Signals";
const PATH = "/org/ondine/Signals";
const IFACE = "org.ondine.Signals";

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

workspace.windowActivated.connect(report);
report(workspace.activeWindow);
