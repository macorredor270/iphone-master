import QtQuick
import QtQuick.Layouts

ColumnLayout {
    id: root

    required property var theme
    property alias title: heading.text
    property alias note: aside.text

    Layout.fillWidth: true
    spacing: 0

    RowLayout {
        Layout.fillWidth: true
        Layout.bottomMargin: root.theme.space2
        spacing: root.theme.space3
        visible: heading.text !== ""

        Text {
            id: heading
            Layout.fillWidth: true
            color: root.theme.text
            font.family: root.theme.family
            font.pixelSize: root.theme.body
            font.weight: Font.DemiBold
        }

        Text {
            id: aside
            visible: text !== ""
            color: root.theme.textMuted
            font.family: root.theme.family
            font.pixelSize: root.theme.small
            font.features: root.theme.tabular
        }
    }
}
