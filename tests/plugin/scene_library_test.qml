import QtQuick
import org.ondine.bridge

// `SceneLibrary` is what the wallpaper selector's gallery is drawn from, so it
// must list the built scenes, skip half-built ones, and know which scene the
// daemon is evaluating.
Item {
    id: root

    property bool done: false

    function leave(code, message) {
        if (root.done) {
            return;
        }
        root.done = true;
        console.log(code === 0 ? "LIBRARY_OK" : "LIBRARY_FAIL " + message);
        Qt.callLater(function () { Qt.exit(code); });
    }

    Timer {
        interval: 0
        running: true
        onTriggered: {
            const scenes = SceneLibrary.scenes;
            const names = scenes.map(function (scene) { return scene.name; });
            if (names.join(",") !== "alpha,beta") {
                return root.leave(1, "scenes are " + names.join(","));
            }
            if (!scenes[0].preview.startsWith("file://")) {
                return root.leave(1, "alpha has no thumbnail: " + scenes[0].preview);
            }
            if (scenes[1].preview !== "") {
                return root.leave(1, "beta must report a missing thumbnail");
            }
            if (SceneLibrary.activeScene !== "alpha") {
                return root.leave(1, "active scene is " + SceneLibrary.activeScene);
            }
            if (!SceneLibrary.directory.endsWith("/ondine/scenes")) {
                return root.leave(1, "directory is " + SceneLibrary.directory);
            }
            return root.leave(0);
        }
    }
}
