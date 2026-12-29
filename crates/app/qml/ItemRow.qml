import QtQuick
import QtQuick.Layouts

// A row with an optional picture, two lines of text and any controls at the end.
Item {
    id: root

    required property var theme
    required property string label
    property string description: ""
    property string picture: ""
    property bool clickable: false
    default property alias actions: slot.data

    signal clicked

    Layout.fillWidth: true
    implicitHeight: 54

    Rectangle {
        anchors.fill: parent
        anchors.leftMargin: -root.theme.space2
        anchors.rightMargin: -root.theme.space2
        radius: root.theme.radiusControl
        color: mouse.pressed ? root.theme.pressed : mouse.containsMouse ? root.theme.hover : "transparent"
        Behavior on color { ColorAnimation { duration: root.theme.fast } }
    }
    Rectangle { width: parent.width; height: 1; color: root.theme.line }

    MouseArea {
        id: mouse
        anchors.fill: parent
        enabled: root.clickable
        hoverEnabled: true
        cursorShape: root.clickable ? Qt.PointingHandCursor : Qt.ArrowCursor
        onClicked: root.clicked()
    }

    RowLayout {
        anchors.fill: parent
        spacing: root.theme.space3

        Image {
            visible: root.picture !== ""
            Layout.preferredWidth: 34
            Layout.preferredHeight: 34
            source: root.picture !== "" ? "file://" + root.picture.split("/").map(encodeURIComponent).join("/") : ""
            sourceSize.width: 68
            sourceSize.height: 68
            asynchronous: true
        }

        ColumnLayout {
            Layout.fillWidth: true
            spacing: 2

            Text {
                Layout.fillWidth: true
                text: root.label
                textFormat: Text.PlainText
                color: root.theme.text
                font.family: root.theme.family
                font.pixelSize: root.theme.body
                elide: Text.ElideRight
            }
            Text {
                visible: text !== ""
                Layout.fillWidth: true
                text: root.description
                textFormat: Text.PlainText
                color: root.theme.textFaint
                font.family: root.theme.family
                font.pixelSize: root.theme.small
                font.features: root.theme.tabular
                elide: Text.ElideRight
            }
        }

        RowLayout {
            id: slot
            spacing: root.theme.space2
        }
    }
}
