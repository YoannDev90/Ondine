import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.ondine.bridge

Kirigami.FormLayout {
    id: page

    // The wallpaper KCM assigns these four to every config page it loads; a page
    // that does not declare them logs "Cannot assign to non-existent property"
    // and never hears about config or screen changes.
    property var configDialog
    property var wallpaperConfiguration
    property var parentLayout
    property var screen

    // Emitted when the user edits a field, so the KCM enables Apply.
    signal configurationChanged()

    // An empty Scene follows whatever `ondine activate` made current.
    property alias cfg_Scene: scenePicker.scene
    property alias cfg_Endpoint: endpointField.text
    property alias cfg_SocketPath: socketField.text

    property bool loading: true
    property bool reachable: false
    property string status: page.tr("Looking for the daemon…")

    // Hosts that do not install Plasma's KLocalizedContext (kcmshell6, our own
    // preview, the package tests) have no i18n() at all.
    function tr(message) {
        return typeof i18n === "function" ? i18n(message) : message;
    }

    Component.onCompleted: loading = false

    // The "follow the activation" entry comes first, exactly like the empty
    // Scene value it stands for.
    function galleryModel() {
        const follow = { "name": "", "label": page.tr("Follow activation"), "preview": "" };
        const entries = [follow];
        const scenes = SceneLibrary.scenes;
        for (let i = 0; i < scenes.length; ++i) {
            const scene = scenes[i];
            entries.push({
                "name": scene.name,
                "label": scene.name,
                "preview": scene.preview
            });
        }
        return entries;
    }

    onCfg_SceneChanged: if (!loading) page.configurationChanged()
    onCfg_EndpointChanged: if (!loading) page.configurationChanged()
    onCfg_SocketPathChanged: if (!loading) page.configurationChanged()

    // The scene the user picked for this screen: "" follows the scene
    // `ondine activate` published, otherwise the name of a built scene.
    QtObject {
        id: scenePicker
        property string scene: ""
    }

    // A gallery, not a drop-down: the whole point is seeing what each scene
    // looks like before choosing it. `SceneLibrary` lists the built scenes and
    // the thumbnail `ondine scenes install` rendered next to each one.
    Item {
        id: galleryFrame
        Kirigami.FormData.isSection: true

        // Fixed cells, so the form can reserve exactly the room the rows need:
        // a GridView cannot report its height before it is laid out.
        readonly property real cellWidth: Kirigami.Units.gridUnit * 10
        readonly property real previewHeight: Math.round(cellWidth * 9 / 16)
        readonly property real cellHeight: previewHeight + Kirigami.Units.smallSpacing * 2
        readonly property int columns: 3
        readonly property int rows: Math.max(1, Math.ceil(gallery.model.length / columns))

        // A FormLayout sizes its children from their implicit size, so both
        // pairs are set: the implicit one is what the row actually uses.
        implicitWidth: cellWidth * columns
        implicitHeight: cellHeight * rows
        Layout.preferredWidth: implicitWidth
        Layout.preferredHeight: implicitHeight

        GridView {
            id: gallery
            anchors.fill: parent
            cellWidth: galleryFrame.cellWidth
            cellHeight: galleryFrame.cellHeight
            interactive: false
            clip: true

            model: page.galleryModel()

            delegate: Item {
                id: tile
                width: GridView.view.cellWidth
                height: GridView.view.cellHeight

                readonly property bool chosen: (modelData.name || "") === scenePicker.scene
                readonly property bool active: modelData.name !== "" && modelData.name === SceneLibrary.activeScene

                Rectangle {
                    id: preview
                    anchors.top: parent.top
                    anchors.horizontalCenter: parent.horizontalCenter
                    width: parent.width - Kirigami.Units.smallSpacing * 2
                    height: galleryFrame.previewHeight
                    radius: Kirigami.Units.smallSpacing
                    color: Kirigami.Theme.alternateBackgroundColor
                    // Chosen is this screen, active is the daemon: they differ
                    // until the user runs `ondine activate`. The border carries
                    // the active one too, so it survives a missing icon theme.
                    border.width: tile.chosen || tile.active ? 2 : 1
                    border.color: tile.chosen ? Kirigami.Theme.highlightColor
                                : tile.active ? Kirigami.Theme.positiveTextColor
                                : Kirigami.Theme.disabledTextColor
                    clip: true

                    Image {
                        // Inset by the border: a child painted over the
                        // rectangle would hide the outline that says which
                        // scene this is.
                        anchors.fill: parent
                        anchors.margins: preview.border.width
                        source: modelData.preview || ""
                        fillMode: Image.PreserveAspectCrop
                        asynchronous: true
                        smooth: true
                    }

                    Kirigami.Icon {
                        anchors.centerIn: parent
                        visible: !modelData.preview
                        implicitWidth: Kirigami.Units.iconSizes.medium
                        implicitHeight: implicitWidth
                        source: modelData.name === "" ? "media-playback-start" : "preferences-desktop-wallpaper"
                        opacity: 0.5
                    }

                    // Marks the scene the daemon is evaluating, which is not
                    // necessarily the one this screen shows.
                    Kirigami.Icon {
                        visible: tile.active
                        anchors.top: parent.top
                        anchors.right: parent.right
                        anchors.margins: Kirigami.Units.smallSpacing / 2
                        implicitWidth: Kirigami.Units.iconSizes.small
                        implicitHeight: implicitWidth
                        source: "emblem-ok-symbolic"
                    }
                }

                // The name sits on the thumbnail: a strip under it would
                // compete with the cell geometry, and Plasma's own tiles do
                // the same.
                Rectangle {
                    anchors.bottom: preview.bottom
                    anchors.horizontalCenter: parent.horizontalCenter
                    width: preview.width - preview.border.width * 2
                    height: nameLabel.implicitHeight + Kirigami.Units.smallSpacing
                    color: "#a0000000"

                    QQC2.Label {
                        id: nameLabel
                        anchors.centerIn: parent
                        width: parent.width - Kirigami.Units.smallSpacing
                        horizontalAlignment: Text.AlignHCenter
                        elide: Text.ElideRight
                        font: Kirigami.Theme.smallFont
                        text: modelData.label
                        color: "white"
                    }
                }

                MouseArea {
                    anchors.fill: parent
                    cursorShape: Qt.PointingHandCursor
                    onClicked: scenePicker.scene = modelData.name || ""
                }
            }
        }
    }

    QQC2.Label {
        Layout.maximumWidth: Kirigami.Units.gridUnit * 30
        Layout.bottomMargin: Kirigami.Units.smallSpacing
        wrapMode: Text.WordWrap
        font: Kirigami.Theme.smallFont
        color: Kirigami.Theme.disabledTextColor
        text: {
            if (SceneLibrary.scenes.length === 0) {
                return page.tr("No scene installed yet. Run `ondine scenes install` to add the shipped scenes, thumbnails included.");
            }
            if (scenePicker.scene === "") {
                const active = SceneLibrary.activeScene;
                return active === ""
                    ? page.tr("This screen follows whatever `ondine activate` published.")
                    : page.tr("This screen follows the activated scene, %1.").arg(active);
            }
            if (scenePicker.scene !== SceneLibrary.activeScene) {
                return page.tr("This screen shows %1, but the daemon still evaluates %2, so the reactivity is that scene's. `ondine activate %1` makes the choice global.")
                    .arg(scenePicker.scene).arg(SceneLibrary.activeScene);
            }
            return page.tr("Picking a tile chooses it for this screen; `ondine activate` changes it everywhere.");
        }
    }

    QQC2.TextField {
        id: endpointField
        Kirigami.FormData.label: page.tr("Daemon endpoint:")
        Layout.preferredWidth: Kirigami.Units.gridUnit * 18
        placeholderText: Defaults.endpoint
    }

    QQC2.TextField {
        id: socketField
        Kirigami.FormData.label: page.tr("Daemon socket:")
        Layout.preferredWidth: Kirigami.Units.gridUnit * 18
        placeholderText: Defaults.socketPath
    }

    RowLayout {
        Kirigami.FormData.isSection: true
        spacing: Kirigami.Units.smallSpacing

        Kirigami.Icon {
            implicitWidth: Kirigami.Units.iconSizes.small
            implicitHeight: implicitWidth
            source: page.reachable ? "network-connect" : "network-disconnect"
            color: page.reachable ? Kirigami.Theme.positiveTextColor : Kirigami.Theme.negativeTextColor
        }

        QQC2.Label {
            Layout.fillWidth: true
            Layout.maximumWidth: Kirigami.Units.gridUnit * 24
            wrapMode: Text.WordWrap
            text: page.status
            color: page.reachable ? Kirigami.Theme.textColor : Kirigami.Theme.negativeTextColor
        }
    }

    // A wallpaper that never reacts is usually a daemon that never started, so
    // the page reports what the daemon is doing right now.
    Timer {
        interval: 2000
        repeat: true
        running: true
        triggeredOnStart: true
        onTriggered: {
            const base = endpointField.text === "" ? Defaults.endpoint.toString() : endpointField.text;
            const request = new XMLHttpRequest();
            request.open("GET", base.replace(/\/+$/, "") + "/state");
            request.timeout = 1500;
            request.onreadystatechange = function () {
                if (request.readyState !== XMLHttpRequest.DONE) {
                    return;
                }
                if (request.status !== 200) {
                    page.reachable = false;
                    page.status = page.tr("No daemon at %1. Start it with: systemctl --user enable --now ondined").arg(base);
                    return;
                }
                try {
                    const state = JSON.parse(request.responseText);
                    const energy = state.channels ? state.channels.energy : 0;
                    page.reachable = true;
                    page.status = page.tr("Daemon running: %1 at %2 Hz, energy %3")
                        .arg(state.scene || page.tr("no scene"))
                        .arg(state.rate_hz.toFixed(0))
                        .arg(energy.toFixed(2));
                } catch (error) {
                    page.reachable = false;
                    page.status = page.tr("The daemon answered with something this page does not understand.");
                }
            };
            request.send();
        }
    }
}
