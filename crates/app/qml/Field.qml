import QtQuick
import QtQuick.Controls

TextField {
    id: root

    required property var theme

    implicitHeight: theme.controlHeight + 4
    leftPadding: theme.space3
    rightPadding: theme.space3
    color: theme.text
    placeholderTextColor: theme.textFaint
    selectionColor: theme.track
    selectedTextColor: theme.text
    font.family: theme.family
    font.pixelSize: theme.body
    verticalAlignment: TextInput.AlignVCenter
    background: Rectangle {
        radius: root.theme.radiusControl
        color: root.theme.sidebar
        border.width: 1
        border.color: root.activeFocus ? root.theme.outline : root.theme.line
    }
}
