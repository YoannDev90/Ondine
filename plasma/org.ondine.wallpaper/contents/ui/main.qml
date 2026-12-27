import QtQuick
import org.kde.plasma.plasmoid
import org.ondine.bridge

WallpaperItem {
    id: root

    // Plasma injects the config entries as `configuration.<Name>`; outside
    // Plasma there is no configuration object at all.
    readonly property var settings: (typeof configuration !== "undefined" && configuration) ? configuration : ({})
    readonly property string scene: settings.Scene || ""
    readonly property string endpoint: settings.Endpoint || ""

    Host {
        anchors.fill: parent
        transport: "auto"
        socketPath: root.settings.SocketPath || Defaults.socketPath
        endpoint: root.endpoint !== "" ? root.endpoint : Defaults.endpoint
        sceneDir: Defaults.sceneFor(root.scene)
    }
}
