import QtQuick
import org.ondine.bridge

Item {
    id: root

    property string socketPath: "__ONDINE_SOCKET__"

    OndineBridge {
        id: bridge
        socketPath: root.socketPath
        Component.onCompleted: installFields()
    }

    // The fields the fake daemon streams: 9 nodes by 24 stems, then 96 by 54.
    // They are read back through the same image provider the wallpaper uses, so
    // the shape on the wire, the shape in the bridge and the shape of the
    // texture QML receives are checked against each other.
    Image {
        id: frondField
        visible: false
        cache: false
        asynchronous: false
        source: bridge.hasFields ? "image://ondine/fronds?" + bridge.fieldRevision : ""
    }

    Image {
        id: waterField
        visible: false
        cache: false
        asynchronous: false
        source: bridge.hasFields ? "image://ondine/water?" + bridge.fieldRevision : ""
    }

    Timer {
        interval: 100
        repeat: true
        running: true
        property int elapsed: 0
        onTriggered: {
            elapsed += interval;
            if (bridge.connected && bridge.energy > 0.5) {
                if (!bridge.hasFields) {
                    console.log("BRIDGE_FAIL no fields after " + bridge.fieldRevision);
                    Qt.exit(1);
                    return;
                }
                if (frondField.sourceSize.width !== 9 || frondField.sourceSize.height !== 24) {
                    console.log("BRIDGE_FAIL fronds " + frondField.sourceSize.width
                                + "x" + frondField.sourceSize.height);
                    Qt.exit(1);
                    return;
                }
                if (Math.abs(bridge.palette - 0.5) > 1e-6) {
                    console.log("BRIDGE_FAIL palette " + bridge.palette);
                    Qt.exit(1);
                    return;
                }
                if (waterField.sourceSize.width !== 96 || waterField.sourceSize.height !== 54) {
                    console.log("BRIDGE_FAIL water " + waterField.sourceSize.width
                                + "x" + waterField.sourceSize.height);
                    Qt.exit(1);
                    return;
                }
                console.log("BRIDGE_OK energy=" + bridge.energy.toFixed(2) + " time=" + bridge.frameTime.toFixed(2)
                            + " palette=" + bridge.palette.toFixed(2)
                            + " fields=" + bridge.fieldRevision
                            + " fronds=" + frondField.sourceSize.width + "x" + frondField.sourceSize.height
                            + " water=" + waterField.sourceSize.width + "x" + waterField.sourceSize.height);
                Qt.exit(0);
            }
            if (elapsed > 5000) {
                console.log("BRIDGE_FAIL status=" + bridge.status + " energy=" + bridge.energy
                            + " fields=" + bridge.fieldRevision);
                Qt.exit(1);
            }
        }
    }
}
