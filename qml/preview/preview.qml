import QtQuick
import org.ondine.bridge

// Rendered from a template by `ondine preview`; the CLI substitutes the paths,
// the frame count, the rate and the size.
Item {
    id: root
    width: __WIDTH__
    height: __HEIGHT__

    readonly property int total: __FRAMES__
    readonly property real rate: __FPS__
    property int frame: 0

    Host {
        id: host
        anchors.fill: parent
        transport: "http"
        endpoint: "http://127.0.0.1:1"
        sceneDir: "file://__SCENE_DIR__"
        animateTime: false
    }

    // A stalled render must fail loudly instead of hanging the CLI forever.
    Timer {
        id: watchdog
        interval: 30000
        repeat: false
        running: true
        onTriggered: {
            console.log("PREVIEW_TIMEOUT frame=" + root.frame + " layer=" + (host.layerItem !== null)
                        + " status=" + host.status);
            Qt.exit(3);
        }
    }

    Timer {
        interval: 100
        repeat: true
        running: true
        onTriggered: {
            if (host.layerItem === null) {
                return;
            }
            stop();
            root.shoot();
        }
    }

    Timer {
        id: settle
        interval: 60
        repeat: false
        onTriggered: root.capture()
    }

    function shoot() {
        if (root.frame >= root.total) {
            Qt.exit(0);
            return;
        }
        root.drive();
        settle.restart();
    }

    // Deterministic signals: a still wallpaper shows nothing, so the clip sweeps
    // the channels to make the reaction of the scene visible.
    function drive() {
        const t = root.frame / root.rate;
        host.time = t;
        host.energy = 0.5 + 0.4 * Math.sin(t * 2.0);
        host.phase = 0.6 * Math.sin(t * 0.7);
        host.spread = 0.5 + 0.5 * Math.sin(t * 1.3);
        host.reach = 0.5 + 0.5 * Math.cos(t * 0.9);
        // A following palette would otherwise stay where it was written in
        // every frame: the preview drives the shader, it does not run the VM.
        // The sweep starts at 0.5, so frame 0 is the palette as authored.
        host.paletteShift = 0.5 + 0.4 * Math.sin(t * 0.9);
    }

    function capture() {
        grabToImage(function (result) {
            const name = "frame-" + ("00" + root.frame).slice(-3) + ".png";
            watchdog.restart();
            if (!result.saveToFile("__OUT_DIR__/" + name)) {
                console.log("PREVIEW_FAIL " + name);
                Qt.exit(1);
                return;
            }
            root.frame += 1;
            root.shoot();
        });
    }
}
