import QtQuick
import org.ondine.bridge

Item {
    id: root
    width: 640
    height: 360

    Host {
        id: host
        anchors.fill: parent
        transport: "http"
        endpoint: "__ONDINE_ENDPOINT__"
        sceneDir: "__ONDINE_SCENE__"
    }

    property int ticks: 0
    property bool channelSeen: false

    Timer {
        interval: 100
        repeat: true
        running: true
        onTriggered: {
            root.ticks += 1;
            if (host.energy > 0.3) {
                root.channelSeen = true;
            }
            if (host.layerItem !== null && root.channelSeen
                    && host.generation >= 0 && host.layers.length > 0) {
                root.finish();
            } else if (root.ticks > 120) {
                console.log("HOST_FAIL layer=" + (host.layerItem !== null)
                            + " energy=" + host.energy + " status=" + host.status
                            + " generation=" + host.generation);
                Qt.exit(1);
            }
        }
    }

    function finish() {
        grabToImage(function(result) {
            var saved = result.saveToFile("__ONDINE_GRAB__");
            console.log("HOST_OK layer=" + (host.layerItem !== null)
                        + " energy=" + host.energy.toFixed(2)
                        + " generation=" + host.generation
                        + " saved=" + saved);
            Qt.exit(saved ? 0 : 1);
        });
    }
}
