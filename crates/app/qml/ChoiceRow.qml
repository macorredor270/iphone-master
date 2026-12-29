import QtQuick
import QtQuick.Layouts

// A label and one button per option; the chosen one is highlighted.
ColumnLayout {
    id: root

    required property var theme
    property string label: ""
    property var options: []
    property string current: ""

    signal chosen(string value)

    Layout.fillWidth: true
    spacing: theme.space2

    Rectangle {
        visible: root.label !== ""
        Layout.fillWidth: true
        implicitHeight: 1
        color: root.theme.line
    }
    Text {
        visible: root.label !== ""
        text: root.label
        color: root.theme.text
        font.family: root.theme.family
        font.pixelSize: root.theme.body
    }
    Flow {
        Layout.fillWidth: true
        Layout.bottomMargin: root.label !== "" ? root.theme.space3 : 0
        spacing: root.theme.space2

        Repeater {
            model: root.options

            TextButton {
                required property var modelData
                theme: root.theme
                primary: modelData.value === root.current
                text: modelData.label
                onClicked: root.chosen(modelData.value)
            }
        }
    }
}
