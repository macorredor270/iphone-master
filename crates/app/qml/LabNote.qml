import QtQuick
import QtQuick.Layouts

// What an operation says: its error, its last message or, with neither, a fixed text.
Text {
    id: root

    required property var theme
    property var op: null
    property string idle: ""

    Layout.fillWidth: true
    visible: text !== ""
    text: op && op.error !== "" ? op.error : op && op.message !== "" ? op.message : idle
    textFormat: Text.PlainText
    color: op && op.error !== "" ? theme.critical : theme.textMuted
    font.family: theme.family
    font.pixelSize: theme.small
    lineHeight: 1.3
    wrapMode: Text.Wrap
}
