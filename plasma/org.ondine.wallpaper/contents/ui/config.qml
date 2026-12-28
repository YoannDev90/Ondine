import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import Qt.labs.folderlistmodel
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

    onCfg_SceneChanged: if (!loading) page.configurationChanged()
    onCfg_EndpointChanged: if (!loading) page.configurationChanged()
    onCfg_SocketPathChanged: if (!loading) page.configurationChanged()

    FolderListModel {
        id: scenes
        folder: Defaults.scenesDir
        showDirs: true
        showFiles: false
        showDotAndDotDot: false
    }

    QQC2.ComboBox {
        id: scenePicker
        Kirigami.FormData.label: page.tr("Scene:")
        Layout.preferredWidth: Kirigami.Units.gridUnit * 18
        textRole: "display"

        // "" means the scene `ondine activate` published.
        property string scene: ""

        model: [page.tr("Follow the activated scene")].concat(built_scenes())
        currentIndex: Math.max(0, model.indexOf(scene))
        onActivated: scene = currentIndex === 0 ? "" : model[currentIndex]

        function built_scenes() {
            const names = [];
            for (let i = 0; i < scenes.count; ++i) {
                names.push(scenes.get(i, "fileName"));
            }
            return names;
        }
    }

    QQC2.Label {
        Layout.maximumWidth: Kirigami.Units.gridUnit * 24
        Layout.bottomMargin: Kirigami.Units.smallSpacing
        wrapMode: Text.WordWrap
        font: Kirigami.Theme.smallFont
        color: Kirigami.Theme.disabledTextColor
        text: page.tr("Ondine shows the scene the daemon runs. Activating another one with `ondine activate` switches every screen that follows the activation.")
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
