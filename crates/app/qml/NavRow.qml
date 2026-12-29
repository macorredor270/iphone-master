import QtQuick

Item {
    id: root

    required property var theme
    required property string text
    property string icon: ""
    property bool selected: false

    signal clicked

    implicitHeight: 32

    Rectangle {
        anchors.fill: parent
        radius: root.theme.radiusControl
        color: mouse.pressed
               ? root.theme.pressed
               : (!root.selected && mouse.containsMouse ? root.theme.hover : "transparent")

        Behavior on color {
            ColorAnimation { duration: root.theme.fast }
        }
    }

    Row {
        anchors.left: parent.left
        anchors.leftMargin: root.theme.space2
        anchors.right: parent.right
        anchors.rightMargin: root.theme.space2
        anchors.verticalCenter: parent.verticalCenter
        spacing: root.theme.space2

        Image {
            visible: root.icon !== ""
            anchors.verticalCenter: parent.verticalCenter
            source: root.icon !== "" ? ("qrc:/icons/" + root.icon + ".svg") : ""
            sourceSize.width: root.theme.icon
            sourceSize.height: root.theme.icon
            width: root.theme.icon
            height: root.theme.icon
            opacity: root.selected ? 1.0 : 0.68

            Behavior on opacity {
                NumberAnimation { duration: root.theme.normal }
            }
        }

        Text {
            anchors.verticalCenter: parent.verticalCenter
            text: root.text
            color: root.selected ? root.theme.text : root.theme.textMuted
            font.family: root.theme.family
            font.pixelSize: root.theme.body
            font.weight: root.selected ? Font.DemiBold : Font.Normal

            Behavior on color {
                ColorAnimation { duration: root.theme.fast }
            }
        }
    }

    MouseArea {
        id: mouse
        anchors.fill: parent
        hoverEnabled: true
        cursorShape: Qt.PointingHandCursor
        onClicked: root.clicked()
    }
}
