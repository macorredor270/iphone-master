import QtQuick
import QtQuick.Layouts

Item {
    id: root

    required property var theme
    required property string label
    property string description: ""
    property string value: ""
    property bool monospace: false
    property bool copyable: false
    property bool showMeter: false
    property real meterPercent: 0
    property color meterColor: theme.text
    property color valueColor: theme.textMuted
    property bool copied: false

    signal copyRequested(string text)

    Layout.fillWidth: true
    implicitHeight: description !== "" ? 54 : theme.row

    // Hover highlight sticks out slightly on copyable rows (MacDots pattern)
    Rectangle {
        anchors.fill: parent
        anchors.leftMargin: -root.theme.space2
        anchors.rightMargin: -root.theme.space2
        radius: root.theme.radiusControl
        color: root.copyable && rowMouse.pressed
               ? root.theme.pressed
               : (root.copyable && rowMouse.containsMouse ? root.theme.hover : "transparent")

        Behavior on color {
            ColorAnimation { duration: root.theme.fast }
        }
    }

    // 1px top hairline separator
    Rectangle {
        width: parent.width
        height: 1
        color: root.theme.line
    }

    RowLayout {
        anchors.fill: parent
        spacing: root.theme.space4

        ColumnLayout {
            Layout.fillWidth: true
            spacing: 2

            Text {
                Layout.fillWidth: true
                text: root.label
                color: root.theme.text
                font.family: root.theme.family
                font.pixelSize: root.theme.body
                font.weight: Font.Normal
                elide: Text.ElideRight
            }

            Text {
                visible: root.description !== ""
                Layout.fillWidth: true
                text: root.description
                color: root.theme.textFaint
                font.family: root.theme.family
                font.pixelSize: root.theme.small
                elide: Text.ElideRight
            }
        }

        Meter {
            visible: root.showMeter
            theme: root.theme
            Layout.preferredWidth: 140
            percent: root.meterPercent
            fillColor: root.meterColor
        }

        RowLayout {
            spacing: root.theme.space2

            Text {
                text: root.copied ? "Copiado" : root.value
                color: root.copied ? root.theme.positive : root.valueColor
                font.family: root.monospace ? root.theme.mono : root.theme.family
                font.pixelSize: root.monospace ? root.theme.small : root.theme.body
                font.features: root.theme.tabular
                elide: Text.ElideMiddle
                Layout.maximumWidth: 320
            }

            Image {
                visible: root.copyable && root.value !== "—" && root.value !== ""
                source: root.copied ? "qrc:/icons/check.svg" : "qrc:/icons/copy.svg"
                sourceSize.width: 14
                sourceSize.height: 14
                width: 14
                height: 14
                opacity: rowMouse.containsMouse || root.copied ? 0.9 : 0.35

                Behavior on opacity {
                    NumberAnimation { duration: root.theme.fast }
                }
            }
        }
    }

    Timer {
        id: copiedTimer
        interval: 1400
        onTriggered: root.copied = false
    }

    MouseArea {
        id: rowMouse
        anchors.fill: parent
        enabled: root.copyable && root.value !== "—" && root.value !== ""
        hoverEnabled: true
        cursorShape: enabled ? Qt.PointingHandCursor : Qt.ArrowCursor
        onClicked: {
            root.copyRequested(root.value);
            root.copied = true;
            copiedTimer.restart();
        }
    }
}
