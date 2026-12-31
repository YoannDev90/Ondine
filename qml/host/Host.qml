import QtQuick

/// Generic wallpaper host: loads the newest compiled layer from `sceneDir`,
/// feeds it the six channels, and keeps the background when nothing is running.
Item {
    id: root

    property url socketPath
    property url endpoint: "http://127.0.0.1:7676"
    property url sceneDir
    property string transport: "auto"

    readonly property int generation: internal.generation
    readonly property var layers: internal.layers
    readonly property var layerItem: layerLoader.item
    readonly property string status: internal.status
    property string background: "#070b10"
    property bool animateTime: true

    property real energy: 0
    property real reach: 0
    property real phase: 0
    property real spread: 0
    property real tint: 0
    property real glow: 0
    property real time: 0

    // The sky the scene did not have to ask for: a moon layer can follow the
    // real phase and height without spending a channel.
    property real moonPhase: 0
    property real moonHeight: 0
    property real sunHeight: 0
    property real cloud: 0

    QtObject {
        id: internal
        property int generation: -1
        property string hash: ""
        property var layers: []
        property var bridge: null
        property bool httpMode: false
        property bool httpPending: false
        property bool manifestPending: false
        property string status: "init"
    }

    Rectangle {
        anchors.fill: parent
        color: root.background
    }

    Loader {
        id: layerLoader
        anchors.fill: parent
        asynchronous: false
        onLoaded: root.bindUniforms()
    }

    NumberAnimation on time {
        from: 0
        to: 100000
        duration: 100000000
        loops: Animation.Infinite
        running: root.animateTime
    }

    Timer {
        interval: 33
        repeat: true
        running: true
        onTriggered: root.pump()
    }

    SceneIndex {
        id: scene
        sceneDir: root.sceneDir
        onManifestChanged: root.adoptManifest()
    }

    Component.onCompleted: root.init()

    function init() {
        root.createBridge();
        root.adoptManifest();
    }

    function createBridge() {
        if (root.transport === "http") {
            internal.httpMode = true;
            return;
        }
        try {
            internal.bridge = Qt.createQmlObject(
                "import QtQuick\nimport org.ondine.bridge\nOndineBridge {}",
                root, "ondine-bridge");
            const path = root.socketPath.toString().replace(/^file:\/\//, "");
            if (path.length > 0) {
                internal.bridge.socketPath = path;
            }
            internal.status = "bridge";
        } catch (error) {
            internal.bridge = null;
            internal.status = "bridge-unavailable";
            internal.httpMode = root.transport === "auto";
        }
    }

    function pump() {
        if (internal.bridge !== null && internal.bridge.connected) {
            root.applyChannels(internal.bridge.energy, internal.bridge.reach,
                               internal.bridge.phase, internal.bridge.spread,
                               internal.bridge.tint, internal.bridge.glow);
            root.applySky(internal.bridge.moonPhase, internal.bridge.moonHeight,
                          internal.bridge.sunHeight, internal.bridge.cloud);
            internal.status = "bridge";
            return;
        }
        if (internal.httpMode) {
            root.pollState();
        }
    }

    function applyChannels(a, b, c, d, e, f) {
        root.energy = a;
        root.reach = b;
        root.phase = c;
        root.spread = d;
        root.tint = e;
        root.glow = f;
    }

    function applySky(a, b, c, d) {
        root.moonPhase = a;
        root.moonHeight = b;
        root.sunHeight = c;
        root.cloud = d;
    }

    function stateUrl() {
        return root.endpoint.toString().replace(/\/+$/, "") + "/state";
    }

    function pollState() {
        if (internal.httpPending) {
            return;
        }
        internal.httpPending = true;
        const xhr = new XMLHttpRequest();
        xhr.onreadystatechange = function () {
            if (xhr.readyState !== XMLHttpRequest.DONE) {
                return;
            }
            internal.httpPending = false;
            if (xhr.status !== 200) {
                internal.status = "http-down";
                return;
            }
            let state;
            try {
                state = JSON.parse(xhr.responseText);
            } catch (error) {
                internal.status = "http-bad-json";
                return;
            }
            const channels = state.channels || {};
            root.applyChannels(channels.energy || 0, channels.reach || 0,
                               channels.phase || 0, channels.spread || 0,
                               channels.tint || 0, channels.glow || 0);
            const sky = state.sky || {};
            root.applySky(sky.moon_phase || 0, sky.moon_height || 0,
                          sky.sun_height || 0, sky.cloud || 0);
            internal.status = "http";
        };
        xhr.open("GET", root.stateUrl());
        xhr.send();
    }

    function adoptManifest() {
        if (scene.error.length > 0) {
            internal.status = scene.error;
        }
        if (scene.layerUrl.toString().length === 0) {
            return;
        }
        if (scene.hash === internal.hash && scene.generation === internal.generation) {
            return;
        }
        internal.hash = scene.hash;
        internal.generation = scene.generation;
        internal.layers = scene.layers;
        if (scene.background.length > 0) {
            root.background = scene.background;
        }
        layerLoader.setSource(scene.layerUrl);
    }

    function bindUniforms() {
        const item = layerLoader.item;
        if (!item) {
            return;
        }
        item.u_chan0 = Qt.binding(function () { return root.energy; });
        item.u_chan1 = Qt.binding(function () { return root.reach; });
        item.u_chan2 = Qt.binding(function () { return root.phase; });
        item.u_chan3 = Qt.binding(function () { return root.spread; });
        item.u_chan4 = Qt.binding(function () { return root.tint; });
        item.u_chan5 = Qt.binding(function () { return root.glow; });
        item.u_time = Qt.binding(function () { return root.time; });
        item.u_moon_phase = Qt.binding(function () { return root.moonPhase; });
        item.u_moon_height = Qt.binding(function () { return root.moonHeight; });
    }
}
