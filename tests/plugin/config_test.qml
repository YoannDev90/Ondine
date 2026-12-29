import QtQuick
import org.ondine.bridge

// The wallpaper KCM injects four properties and reads a signal back; a page
// that misses them logs errors and never repaints its labels.
Item {
    id: root

    property bool done: false
    property int ticks: 0

    function leave(code, message) {
        if (root.done) {
            return;
        }
        root.done = true;
        console.log(code === 0 ? "CONFIG_OK" : "CONFIG_FAIL " + message);
        Qt.callLater(function () { Qt.exit(code); });
    }

    Loader {
        id: loader
        asynchronous: false
        source: Qt.resolvedUrl("../../plasma/org.ondine.wallpaper/contents/ui/config.qml")
    }

    // Repeats, so a page that never finishes loading fails the test instead of
    // leaving it waiting on a timer that will not fire again.
    Timer {
        interval: 40
        repeat: true
        running: true
        onTriggered: {
            root.ticks += 1;
            if (loader.status === Loader.Loading) {
                if (root.ticks > 250) {
                    return root.leave(1, "the page did not load: " + loader.errorString());
                }
                return;
            }
            if (loader.status !== Loader.Ready) {
                return root.leave(1, "the page did not load: " + loader.errorString());
            }
            const page = loader.item;
            for (const name of ["configDialog", "wallpaperConfiguration", "parentLayout", "screen"]) {
                if (!(name in page)) {
                    return root.leave(1, "missing property " + name);
                }
            }
            if (!("configurationChanged" in page)) {
                return root.leave(1, "missing configurationChanged signal");
            }
            if (page.cfg_Scene !== "" || page.cfg_Endpoint !== "" || page.cfg_SocketPath !== "") {
                return root.leave(1, "the page must start on the activated scene and default endpoints");
            }
            if (page.tr("Scene:") !== "Scene:") {
                return root.leave(1, "tr() must fall back to the source string without i18n()");
            }
            if (page.children.length < 6) {
                return root.leave(1, "the form has " + page.children.length + " rows");
            }
            root.leave(0);
        }
    }
}
