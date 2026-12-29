import QtQuick

Rectangle {
    id: root

    required property var theme
    property real percent: 0
    property color fillColor: theme.text

    color: theme.track
    implicitHeight: 4
    radius: height / 2

    Rectangle {
        color: root.fillColor
        height: parent.height
        radius: parent.radius
        width: parent.width * Math.max(0, Math.min(100, root.percent)) / 100

        Behavior on width {
            NumberAnimation {
                duration: root.theme.normal
                easing.type: root.theme.easing
            }
        }
    }
}
