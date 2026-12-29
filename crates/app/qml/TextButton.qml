import QtQuick

Rectangle {
    id: root

    required property var theme
    property alias text: label.text
    property bool primary: false
    property bool destructive: false

    signal clicked

    implicitHeight: theme.controlHeight
    implicitWidth: label.implicitWidth + theme.space3 * 2
    radius: theme.radiusControl
    color: primary
           ? theme.text
           : destructive
             ? (mouse.pressed ? "#38ff6166" : mouse.containsMouse ? "#24ff6166" : theme.control)
             : (mouse.pressed ? theme.track : mouse.containsMouse ? theme.pressed : theme.control)
    opacity: !enabled ? 0.4 : (primary && mouse.containsMouse ? 0.88 : 1.0)
    scale: mouse.pressed ? 0.94 : 1.0

    Behavior on scale {
        NumberAnimation {
            duration: root.theme.normal
            easing.type: root.theme.easing
        }
    }

    Behavior on color {
        ColorAnimation {
            duration: root.theme.fast
        }
    }

    Text {
        id: label
        anchors.centerIn: parent
        color: root.primary ? root.theme.window : (root.destructive ? root.theme.critical : root.theme.text)
        font.family: root.theme.family
        font.pixelSize: root.theme.body
        font.weight: root.primary ? Font.DemiBold : Font.Normal
    }

    MouseArea {
        id: mouse
        anchors.fill: parent
        hoverEnabled: true
        cursorShape: Qt.PointingHandCursor
        onClicked: root.clicked()
    }
}
