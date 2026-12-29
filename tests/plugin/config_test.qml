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

            // The gallery is the reason this page exists: every installed scene
            // must be a tile, with the thumbnail `ondine scenes install` made.
            const model = page.galleryModel();
            const names = model.map(function (entry) { return entry.name; }).join(",");
            if (names !== ",alpha,beta") {
                return root.leave(1, "gallery holds [" + names + "]");
            }
            if (!model[1].preview.startsWith("file://")) {
                return root.leave(1, "alpha has no thumbnail in the gallery");
            }
            if (model[0].label === "") {
                return root.leave(1, "the follow-activation tile needs a label");
            }

            // Picking a tile must reach the KCM as a config change.
            let announced = 0;
            page.configurationChanged.connect(function () { announced += 1; });
            page.cfg_Scene = "beta";
            if (announced !== 1) {
                return root.leave(1, "choosing a scene announced " + announced + " changes");
            }
            if (page.cfg_Scene !== "beta") {
                return root.leave(1, "cfg_Scene is " + page.cfg_Scene);
            }
            root.leave(0);
        }
    }
}
