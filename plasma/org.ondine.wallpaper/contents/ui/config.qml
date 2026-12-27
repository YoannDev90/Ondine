import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import Qt.labs.folderlistmodel
import org.kde.kirigami as Kirigami
import org.ondine.bridge

Kirigami.FormLayout {
    id: page

    // Empty means "whatever `ondine activate` made current".
    property alias cfg_Scene: scenePicker.value
    property alias cfg_Endpoint: endpointField.text
    property alias cfg_SocketPath: socketField.text

    FolderListModel {
        id: scenes
        folder: Defaults.scenesDir
        showDirs: true
        showFiles: false
        showDotAndDotDot: false
    }

    QQC2.ComboBox {
        id: scenePicker
        Kirigami.FormData.label: i18n("Scene:")
        textRole: "display"
        // The first row follows the activated scene, the rest are built scenes.
        model: {
            const names = ["Follow activation"];
            for (let i = 0; i < scenes.count; i++) {
                names.push(scenes.get(i, "fileName"));
            }
            return names;
        }
        property string value: ""

        onActivated: {
            value = index === 0 ? "" : model[index];
        }
        Component.onCompleted: {
            if (value !== "") {
                const index = model.indexOf(value);
                if (index > 0) {
                    currentIndex = index;
                }
            }
        }
    }

    QQC2.TextField {
        id: endpointField
        Kirigami.FormData.label: i18n("Daemon endpoint:")
        placeholderText: Defaults.endpoint
    }

    QQC2.TextField {
        id: socketField
        Kirigami.FormData.label: i18n("Daemon socket:")
        placeholderText: Defaults.socketPath
    }

    QQC2.Label {
        id: status
        Kirigami.FormData.isSection: true
        opacity: 0.8
        wrapMode: Text.WordWrap
        text: i18n("Checking the daemon...")
    }

    // A wallpaper that never reacts is usually a daemon that never started, so
    // the page reports what the daemon is doing right now.
    Timer {
        interval: 2000
        repeat: true
        running: true
        triggeredOnStart: true
        onTriggered: {
            const target = endpointField.text === "" ? Defaults.endpoint : endpointField.text;
            const request = new XMLHttpRequest();
            request.open("GET", target + "/state");
            request.onreadystatechange = function () {
                if (request.readyState !== XMLHttpRequest.DONE) {
                    return;
                }
                if (request.status !== 200) {
                    status.text = i18n("Daemon unreachable at %1", target);
                    return;
                }
                try {
                    const state = JSON.parse(request.responseText);
                    const energy = state.channels ? state.channels.energy : 0;
                    status.text = i18n("Daemon running: scene %1, energy %2, %3 Hz",
                                       state.scene || "default", energy.toFixed(2), state.rate_hz.toFixed(0));
                } catch (error) {
                    status.text = i18n("Daemon answered with something unexpected");
                }
            };
            request.send();
        }
    }
}
