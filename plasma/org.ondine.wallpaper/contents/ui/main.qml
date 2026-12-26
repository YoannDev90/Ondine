import QtQuick
import org.kde.plasma.plasmoid
import org.ondine.bridge

WallpaperItem {
    id: root

    Host {
        anchors.fill: parent
        transport: "auto"
        socketPath: Defaults.socketPath
        endpoint: Defaults.endpoint
        sceneDir: Defaults.sceneDir
    }
}
