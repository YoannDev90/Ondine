import QtQuick
import org.ondine.bridge

// `Defaults` is the single source of truth for paths, so the config page's
// scene picker must agree with what `ondine activate` publishes.
Item {
    // `Qt.exit()` is ignored before the event loop runs, hence the deferral.
    id: root

    function leave(code, message) {
        console.log(code === 0 ? "DEFAULTS_OK" : "DEFAULTS_FAIL " + message);
        Qt.callLater(function () { Qt.exit(code); });
    }

    Timer {
        interval: 0
        running: true
        onTriggered: {
            const scenes = Defaults.scenesDir.toString();
            if (!scenes.endsWith("/ondine/scenes")) {
                return root.leave(1, "scenesDir is " + scenes);
            }
            if (Defaults.sceneFor("") !== Defaults.sceneDir) {
                return root.leave(1, "an empty name must follow the activated scene");
            }
            const swirl = Defaults.sceneFor("swirl").toString();
            if (!swirl.endsWith("/ondine/scenes/swirl/build")) {
                return root.leave(1, "sceneFor is " + swirl);
            }
            if (!Defaults.endpoint.toString().startsWith("http")) {
                return root.leave(1, "endpoint is " + Defaults.endpoint);
            }
            return root.leave(0, "");
        }
    }
}
