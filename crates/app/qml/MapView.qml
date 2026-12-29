import QtQuick

// OpenStreetMap with the position of each device.
Rectangle {
    id: root

    required property var uiTheme
    required property var ctrl
    property var devices: []
    property string selectedId: ""
    property bool follow: true
    property string framedId: ""

    signal picked(string id)
    signal tapped(real lat, real lon)

    // Centre of the view, from 0 to 1 over the whole world
    property real centerX: 0.4897
    property real centerY: 0.3770
    property int zoom: 5

    readonly property int tiles: Math.pow(2, zoom)
    readonly property real worldSize: 256 * tiles
    readonly property real originX: Math.round(centerX * worldSize - width / 2)
    readonly property real originY: Math.round(centerY * worldSize - height / 2)
    readonly property var target: {
        for (var i = 0; i < devices.length; i++) {
            if (devices[i].id === selectedId && devices[i].location)
                return devices[i].location;
        }
        return null;
    }

    function worldX(lon) { return (lon + 180) / 360; }
    function worldY(lat) {
        var s = Math.sin(lat * Math.PI / 180);
        return 0.5 - Math.log((1 + s) / (1 - s)) / (4 * Math.PI);
    }
    function latitude(y) { return Math.atan(Math.sinh(Math.PI * (1 - 2 * y))) * 180 / Math.PI; }
    function mod(a, n) { return ((a % n) + n) % n; }

    function moveTo(x, y) {
        centerX = mod(x, 1);
        centerY = Math.max(0, Math.min(1, y));
    }

    // Keeps the point under (px, py) in place
    function zoomBy(step, px, py) {
        if (follow && target) {
            px = width / 2;
            py = height / 2;
        }
        var next = Math.max(2, Math.min(19, zoom + step));
        if (next === zoom)
            return;
        var x = (originX + px) / worldSize, y = (originY + py) / worldSize;
        zoom = next;
        moveTo(x - (px - width / 2) / worldSize, y - (py - height / 2) / worldSize);
    }

    function goToTarget() {
        if (!target)
            return;
        follow = true;
        // A new position keeps the zoom the user chose
        if (framedId !== selectedId)
            zoom = Math.max(zoom, 17);
        framedId = selectedId;
        moveTo(worldX(target.longitude), worldY(target.latitude));
    }

    onSelectedIdChanged: goToTarget()
    onTargetChanged: if (follow) goToTarget()

    color: "#d6d6d6"
    radius: uiTheme.radiusControl
    clip: true

    Repeater {
        id: grid
        readonly property int columns: Math.ceil(root.width / 256) + 1
        readonly property int rows: Math.ceil(root.height / 256) + 1
        model: columns * rows

        // Each image takes the next column or row when it leaves the view, so a pan only loads
        // the tiles that appear.
        Image {
            id: tile
            required property int index
            readonly property int firstColumn: Math.floor(root.originX / 256)
            readonly property int firstRow: Math.floor(root.originY / 256)
            readonly property int column: firstColumn + root.mod(index % grid.columns - firstColumn, grid.columns)
            readonly property int row: firstRow + root.mod(Math.floor(index / grid.columns) - firstRow, grid.rows)
            readonly property int tileX: root.mod(column, root.tiles)
            property int arrivals: 0

            x: column * 256 - root.originX
            y: row * 256 - root.originY
            width: 256
            height: 256
            asynchronous: true
            source: {
                arrivals;
                if (!root.visible || row < 0 || row >= root.tiles)
                    return "";
                return root.ctrl.map_tile(root.zoom, tileX, row);
            }

            Connections {
                target: root.ctrl
                function onTile_ready(z, x, y) {
                    if (z === root.zoom && x === tile.tileX && y === tile.row)
                        tile.arrivals++;
                }
            }
        }
    }

    MouseArea {
        anchors.fill: parent
        cursorShape: pressed ? Qt.ClosedHandCursor : Qt.OpenHandCursor
        preventStealing: true
        property real lastX: 0
        property real lastY: 0
        property bool dragged: false

        onPressed: function(mouse) {
            lastX = mouse.x;
            lastY = mouse.y;
            dragged = false;
        }
        onClicked: function(mouse) {
            if (!dragged)
                root.tapped(root.latitude((root.originY + mouse.y) / root.worldSize),
                            root.mod((root.originX + mouse.x) / root.worldSize, 1) * 360 - 180);
        }
        onPositionChanged: function(mouse) {
            // A finger or mouse shakes a little during a click.
            if (!dragged && Math.abs(mouse.x - lastX) + Math.abs(mouse.y - lastY) < 6)
                return;
            dragged = true;
            root.follow = false;
            root.moveTo(root.centerX - (mouse.x - lastX) / root.worldSize,
                        root.centerY - (mouse.y - lastY) / root.worldSize);
            lastX = mouse.x;
            lastY = mouse.y;
        }
        onDoubleClicked: function(mouse) { root.zoomBy(1, mouse.x, mouse.y); }

        property real turned: 0
        onWheel: function(wheel) {
            turned += wheel.angleDelta.y;
            var steps = turned > 0 ? Math.floor(turned / 120) : Math.ceil(turned / 120);
            turned -= steps * 120;
            if (steps !== 0)
                root.zoomBy(steps, wheel.x, wheel.y);
        }
    }

    Repeater {
        model: root.devices.filter(function(d) { return d.location; })

        Item {
            id: marker
            required property var modelData
            readonly property var place: modelData.location
            readonly property bool chosen: modelData.id === root.selectedId
            readonly property color tint: modelData.online ? "#1a73e8" : "#6b6b70"
            readonly property real metresPerPixel: 156543.03392 * Math.cos(place.latitude * Math.PI / 180) / root.tiles
            x: Math.round(root.worldX(place.longitude) * root.worldSize - root.originX)
            y: Math.round(root.worldY(place.latitude) * root.worldSize - root.originY)
            z: chosen ? 1 : 0

            Rectangle {
                anchors.centerIn: parent
                width: 2 * marker.place.accuracy / marker.metresPerPixel
                height: width
                radius: width / 2
                visible: width > 20
                color: Qt.alpha(marker.tint, 0.14)
                border.color: Qt.alpha(marker.tint, 0.5)
            }

            Rectangle {
                anchors.centerIn: parent
                width: marker.chosen ? 18 : 14
                height: width
                radius: width / 2
                color: marker.tint
                border.color: "white"
                border.width: 3

                MouseArea {
                    anchors.fill: parent
                    anchors.margins: -6
                    cursorShape: Qt.PointingHandCursor
                    onClicked: root.picked(marker.modelData.id)
                }
            }

            Rectangle {
                anchors.horizontalCenter: parent.horizontalCenter
                y: 14
                width: name.implicitWidth + 12
                height: 20
                radius: 5
                color: "#e6141415"

                Text {
                    id: name
                    anchors.centerIn: parent
                    text: marker.modelData.name
                    color: root.uiTheme.text
                    font.family: root.uiTheme.family
                    font.pixelSize: 11
                }
            }
        }
    }

    Column {
        anchors.top: parent.top
        anchors.right: parent.right
        anchors.margins: root.uiTheme.space3
        spacing: root.uiTheme.space1

        Repeater {
            model: ["+", "−", "◎"]

            Rectangle {
                required property int index
                required property string modelData
                width: 30
                height: 30
                radius: root.uiTheme.radiusControl
                color: press.pressed ? "#3a3a3d" : "#e6141415"
                Accessible.role: Accessible.Button
                Accessible.name: ["Acercar", "Alejar", "Centrar en el dispositivo"][index]

                Text {
                    anchors.centerIn: parent
                    text: parent.modelData
                    color: parent.index === 2 && root.follow ? "#6aa9ff" : root.uiTheme.text
                    font.pixelSize: 16
                }

                MouseArea {
                    id: press
                    anchors.fill: parent
                    cursorShape: Qt.PointingHandCursor
                    onClicked: {
                        if (parent.index === 2) {
                            root.framedId = "";
                            root.goToTarget();
                        } else
                            root.zoomBy(parent.index === 0 ? 1 : -1, root.width / 2, root.height / 2);
                    }
                }
            }
        }
    }

    // Required by the OpenStreetMap licence
    Rectangle {
        anchors.right: parent.right
        anchors.bottom: parent.bottom
        width: credit.implicitWidth + 10
        height: 18
        color: "#ccffffff"

        Text {
            id: credit
            anchors.centerIn: parent
            text: "© OpenStreetMap contributors"
            color: "#333333"
            font.pixelSize: 10
        }

        MouseArea {
            anchors.fill: parent
            cursorShape: Qt.PointingHandCursor
            onClicked: Qt.openUrlExternally("https://www.openstreetmap.org/copyright")
        }
    }
}
