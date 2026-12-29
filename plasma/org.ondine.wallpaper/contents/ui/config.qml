import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kcmutils as KCM
import org.kde.kirigami as Kirigami
import org.ondine.bridge

// Laid out like Plasma's own image wallpaper page: the settings rows on top,
// then a separator, a section header and a grid of thumbnails that fills the
// window. `KCM.GridDelegate` is the tile Plasma draws everywhere -- name under
// the thumbnail, subtitle in small print, highlight border on the current one --
// so the page looks native instead of approximating it.
ColumnLayout {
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
    property alias cfg_Scene: sceneChoice.scene
    property alias cfg_Endpoint: endpointField.text
    property alias cfg_SocketPath: socketField.text

    property bool loading: true
    property bool reachable: false
    property string status: page.tr("Looking for the daemon…")

    spacing: 0

    // Hosts that do not install Plasma's KLocalizedContext (kcmshell6, our own
    // preview, the package tests) have no i18n() at all. Arguments go through
    // i18n() itself: translating first and calling .arg() after leaves the
    // placeholder markers Ki18n inserts for arguments it never received.
    function tr(message, ...args) {
        if (typeof i18n === "function") {
            return i18n(message, ...args);
        }
        return message.replace(/%(\d+)/g, function (match, number) {
            const value = args[number - 1];
            return value === undefined ? match : String(value);
        });
    }

    Component.onCompleted: {
        loading = false;
        // Align the columns with the rows the wallpaper KCM draws itself, the
        // way Plasma's own wallpaper pages do.
        if (typeof appearanceRoot !== "undefined" && parentLayout) {
            twinFormLayouts.push(parentLayout);
        }
        page.syncCurrent();
    }

    // The "follow the activation" entry comes first, exactly like the empty
    // Scene value it stands for.
    function galleryModel() {
        const follow = {
            "name": "",
            "label": page.tr("Follow activation"),
            "subtitle": page.tr("Whichever scene ondine activate published"),
            "preview": ""
        };
        const entries = [follow];
        const scenes = SceneLibrary.scenes;
        for (let i = 0; i < scenes.length; ++i) {
            const scene = scenes[i];
            entries.push({
                "name": scene.name,
                "label": scene.name,
                "subtitle": scene.subtitle || "",
                "preview": scene.preview
            });
        }
        return entries;
    }

    function sceneIndex(name) {
        const entries = page.galleryModel();
        for (let i = 0; i < entries.length; ++i) {
            if (entries[i].name === name) {
                return i;
            }
        }
        return 0;
    }

    function syncCurrent() {
        if (gridView && gridView.view) {
            gridView.view.currentIndex = page.sceneIndex(sceneChoice.scene);
        }
    }

    onCfg_SceneChanged: {
        if (loading) {
            return;
        }
        page.syncCurrent();
        page.configurationChanged();
    }
    onCfg_EndpointChanged: if (!loading) page.configurationChanged()
    onCfg_SocketPathChanged: if (!loading) page.configurationChanged()

    // The scene the user picked for this screen: "" follows the scene
    // `ondine activate` published, otherwise the name of a built scene.
    QtObject {
        id: sceneChoice
        property string scene: ""
    }

    Kirigami.FormLayout {
        Layout.fillWidth: true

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
    }

    Kirigami.Separator {
        Layout.fillWidth: true
        Layout.topMargin: Kirigami.Units.largeSpacing
    }

    Kirigami.InlineViewHeader {
        Layout.fillWidth: true
        text: page.tr("Scenes")
        actions: [
            Kirigami.Action {
                icon.name: "view-refresh-symbolic"
                text: page.tr("Refresh")
                Accessible.name: page.tr("Look for newly installed scenes")
                onTriggered: SceneLibrary.reload()
            },
            Kirigami.Action {
                icon.name: "document-open-folder"
                text: page.tr("Open Scene Folder")
                Accessible.name: page.tr("Open the folder the scenes are built into")
                enabled: SceneLibrary.directory !== ""
                onTriggered: Qt.openUrlExternally("file://" + SceneLibrary.directory)
            }
        ]
    }

    Rectangle {
        Layout.fillWidth: true
        Layout.fillHeight: true

        Kirigami.Theme.inherit: false
        Kirigami.Theme.colorSet: Kirigami.Theme.View
        color: Kirigami.Theme.backgroundColor

        KCM.GridView {
            id: gridView
            anchors.fill: parent

            framedView: false

            view.model: page.galleryModel()

            // Cell sizes from the screen's aspect ratio, as Plasma's image page
            // does, so a tile has the shape of the wallpaper it stands for.
            view.implicitCellWidth: {
                const factor = Screen.width / Screen.height;
                return factor * Kirigami.Units.gridUnit * 6 + Kirigami.Units.smallSpacing * 2;
            }
            view.implicitCellHeight: {
                return Kirigami.Units.gridUnit * 6 + Kirigami.Units.smallSpacing * 2 + Kirigami.Units.gridUnit * 3;
            }

            view.reuseItems: true

            view.delegate: KCM.GridDelegate {
                id: tile

                readonly property bool running: modelData.name !== ""
                                                && modelData.name === SceneLibrary.activeScene

                text: modelData.label
                subtitle: tile.running ? page.tr("Active") : modelData.subtitle
                // Drawn here, not by the delegate: the follow-activation tile has
                // no picture and still needs something to look at.
                thumbnailAvailable: true

                thumbnail: Item {
                    anchors.fill: parent

                    Image {
                        anchors.fill: parent
                        visible: modelData.preview !== ""
                        source: modelData.preview
                        fillMode: Image.PreserveAspectCrop
                        asynchronous: true
                        retainWhileLoading: true
                        cache: false
                        smooth: true
                    }

                    Kirigami.Icon {
                        anchors.centerIn: parent
                        visible: modelData.preview === ""
                        implicitWidth: Kirigami.Units.iconSizes.large
                        implicitHeight: implicitWidth
                        source: modelData.name === "" ? "media-playback-start" : "preferences-desktop-wallpaper"
                        opacity: 0.6
                    }
                }

                // The two actions Plasma puts on its own wallpaper tiles, with
                // the meaning they have here: the picture, and where it lives.
                actions: [
                    Kirigami.Action {
                        icon.name: "document-open"
                        text: page.tr("Open Preview")
                        enabled: modelData.preview !== ""
                        onTriggered: Qt.openUrlExternally(modelData.preview)
                    },
                    Kirigami.Action {
                        icon.name: "document-open-folder"
                        text: page.tr("Open Scene Folder")
                        enabled: modelData.name !== ""
                        onTriggered: Qt.openUrlExternally("file://" + SceneLibrary.directory + "/" + modelData.name)
                    }
                ]

                onClicked: {
                    sceneChoice.scene = modelData.name;
                    GridView.currentIndex = index;
                }
            }
        }

        QQC2.Label {
            anchors.centerIn: parent
            width: Math.min(parent.width - Kirigami.Units.gridUnit * 4, Kirigami.Units.gridUnit * 30)
            visible: SceneLibrary.scenes.length === 0
            horizontalAlignment: Text.AlignHCenter
            wrapMode: Text.WordWrap
            color: Kirigami.Theme.disabledTextColor
            text: page.tr("No scene installed yet. Run `ondine scenes install` to add the shipped scenes, thumbnails included.")
        }
    }

    Connections {
        target: SceneLibrary
        function onScenesChanged() {
            page.syncCurrent();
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
                    page.status = page.tr("No daemon at %1. Start it with: systemctl --user enable --now ondined", base);
                    return;
                }
                try {
                    const state = JSON.parse(request.responseText);
                    const energy = state.channels ? state.channels.energy : 0;
                    page.reachable = true;
                    page.status = page.tr("Daemon running: %1 at %2 Hz, energy %3",
                        state.scene || page.tr("no scene"),
                        state.rate_hz.toFixed(0),
                        energy.toFixed(2));
                } catch (error) {
                    page.reachable = false;
                    page.status = page.tr("The daemon answered with something this page does not understand.");
                }
            };
            request.send();
        }
    }
}
