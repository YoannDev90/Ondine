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
    // Where the two solved fields come from: the bridge's image provider over
    // the socket, or the daemon's PNG route over HTTP. The revision in the
    // query is what makes QML ask for the image again, so a stream of texels
    // reaches a sampler without a custom texture type.
    readonly property string frondSource: {
        if (internal.bridge !== null && internal.bridge.hasFields) {
            return "image://ondine/fronds?" + internal.bridge.fieldRevision;
        }
        if (internal.httpFronds > 0) {
            return root.fieldUrl("fronds");
        }
        return "";
    }

    readonly property string waterSource: {
        if (internal.bridge !== null && internal.bridge.hasFields) {
            return "image://ondine/water?" + internal.bridge.fieldRevision;
        }
        if (internal.httpWater > 0) {
            return root.fieldUrl("water");
        }
        return "";
    }

    // True once a field has actually decoded, so a scene can tell a live
    // sampler from a placeholder, and so a test can wait for the texels.
    readonly property bool frondsLive: root.frondSource.length > 0
                                       && frondField.status === Image.Ready
    readonly property bool waterLive: root.waterSource.length > 0
                                      && waterField.status === Image.Ready

    property real moonPhase: 0
    property real moonHeight: 0
    property real sunHeight: 0
    property real cloud: 0
    // Where the palette sits. 0.5 is the ramp as written; a scene that wrote
    // `palette: […] follows <value>` slides it with this.
    property real paletteShift: 0.5

    QtObject {
        id: internal
        property int generation: -1
        property string hash: ""
        property var layers: []
        property var bridge: null
        property bool httpMode: false
        property bool httpPending: false
        // The field shapes the daemon reported over HTTP: zero means this
        // scene solves nothing and the samplers keep the empty texel.
        property int httpFronds: 0
        property int httpWater: 0
        property int httpRevision: 0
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

    // The two solved fields, read through the bridge's image provider. A
    // revision in the query makes QML ask for the image again, which is how a
    // stream of 96x54 texels reaches a sampler without a custom texture type.
    // Eight bits is not a compromise here: the wire is eight bits, and Qt
    // renders an item into an RGBA8 layer before a ShaderEffect samples it.
    // Visible on purpose: a ShaderEffectSource renders nothing from a hidden
    // item, and the size of the image is the grid the daemon solved on.
    Image {
        id: frondField
        cache: false
        asynchronous: false
        fillMode: Image.Pad
        source: root.frondSource
    }

    Image {
        id: waterField
        cache: false
        asynchronous: false
        fillMode: Image.Pad
        source: root.waterSource
    }

    // Where the samplers point until there is a field: one transparent texel.
    // An unbound sampler reads undefined values, and a scene that samples one
    // can vanish altogether, which is worse than a still picture.
    Item {
        id: emptyField
        width: 1
        height: 1
    }

    ShaderEffectSource {
        id: frondTexture
        sourceItem: root.frondSource.length > 0 ? frondField : emptyField
        width: sourceItem ? sourceItem.width : 1
        height: sourceItem ? sourceItem.height : 1
        // A ShaderEffectSource draws its texture where it sits, so both are
        // parked outside the frame: the wallpaper only wants what they hand to
        // the samplers.
        x: -10000
        y: -10000
        live: true
        hideSource: true
        smooth: true
    }

    ShaderEffectSource {
        id: waterTexture
        sourceItem: root.waterSource.length > 0 ? waterField : emptyField
        width: sourceItem ? sourceItem.width : 1
        height: sourceItem ? sourceItem.height : 1
        x: -10000
        y: -10000
        live: true
        hideSource: true
        smooth: true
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
            // Before any image below asks for `image://ondine/...`.
            internal.bridge.installFields();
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
                          internal.bridge.sunHeight, internal.bridge.cloud,
                          internal.bridge.palette);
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

    function applySky(a, b, c, d, e) {
        root.moonPhase = a;
        root.moonHeight = b;
        root.sunHeight = c;
        root.cloud = d;
        root.paletteShift = e;
    }

    function stateUrl() {
        return root.endpoint.toString().replace(/\/+$/, "") + "/state";
    }

    function fieldUrl(name) {
        return root.endpoint.toString().replace(/\/+$/, "")
                + "/fields/" + name + ".png?r=" + internal.httpRevision;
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
            // An older daemon has no palette reading, and `|| 0.5` would be
            // wrong the other way: a real 0 is falsy and would read as neutral.
            root.applySky(sky.moon_phase || 0, sky.moon_height || 0,
                          sky.sun_height || 0, sky.cloud || 0,
                          sky.palette === undefined ? 0.5 : sky.palette);
            const fields = state.fields || null;
            internal.httpRevision = fields !== null ? (fields.revision || 0) : 0;
            internal.httpFronds = fields !== null && fields.fronds ? fields.fronds.width : 0;
            internal.httpWater = fields !== null && fields.water ? fields.water.width : 0;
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
        // Only a scene whose palette follows a value declares the property, and
        // writing to one it does not have logs an error on every load.
        if ("u_palette" in item) {
            item.u_palette = Qt.binding(function () { return root.paletteShift; });
        }
        // A scene that simulates nothing declares neither sampler, and asking
        // for a property it does not have would log an error on every load.
        if ("u_fronds" in item) {
            item.u_fronds = Qt.binding(function () { return frondTexture; });
        }
        if ("u_water" in item) {
            item.u_water = Qt.binding(function () { return waterTexture; });
        }
    }
}
