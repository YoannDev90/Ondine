import QtQuick
import org.ondine.bridge

Item {
    id: root

    property string socketPath: "__ONDINE_SOCKET__"

    OndineBridge {
        id: bridge
        socketPath: root.socketPath
    }

    Timer {
        interval: 100
        repeat: true
        running: true
        property int elapsed: 0
        onTriggered: {
            elapsed += interval;
            if (bridge.connected && bridge.energy > 0.5) {
                console.log("BRIDGE_OK energy=" + bridge.energy.toFixed(2) + " time=" + bridge.frameTime.toFixed(2));
                Qt.exit(0);
            }
            if (elapsed > 5000) {
                console.log("BRIDGE_FAIL status=" + bridge.status + " energy=" + bridge.energy);
                Qt.exit(1);
            }
        }
    }
}
