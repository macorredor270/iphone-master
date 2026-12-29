import QtQuick
import QtQuick.Layouts

// A number and its last minute as a line.
ColumnLayout {
    id: root

    required property var theme
    required property string label
    property string value: "—"
    property real ceiling: 0
    property var points: []

    readonly property int kept: 60

    function add(point) {
        points = points.concat([point]).slice(-kept);
        line.requestPaint();
    }

    Layout.fillWidth: true
    spacing: theme.space1

    Text {
        text: root.label
        color: root.theme.textMuted
        font.family: root.theme.family
        font.pixelSize: root.theme.small
    }
    Text {
        text: root.value
        color: root.theme.text
        font.family: root.theme.display
        font.pixelSize: root.theme.page
        font.weight: Font.DemiBold
        font.features: root.theme.tabular
    }
    Canvas {
        id: line
        Layout.fillWidth: true
        implicitHeight: 40
        onPaint: {
            var c = getContext("2d");
            c.reset();
            if (root.points.length < 2)
                return;
            var top = Math.max(root.ceiling, Math.max.apply(null, root.points), 1);
            c.strokeStyle = root.theme.text;
            c.lineWidth = 1.5;
            c.beginPath();
            root.points.forEach(function(point, i) {
                c.lineTo(width * (i + root.kept - root.points.length) / (root.kept - 1),
                         height - 1 - (height - 2) * point / top);
            });
            c.stroke();
        }
    }
}
