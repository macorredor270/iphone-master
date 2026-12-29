import QtQuick
import QtQuick.Layouts

// Card in the corner, over any page, with what has just arrived by AirDrop.
Rectangle {
    id: root

    required property var uiTheme
    required property var ctrl

    readonly property int shownItems: 4
    readonly property var items: JSON.parse(ctrl.airdrop_received_json)

    visible: items.length > 0
    width: 360
    height: content.implicitHeight + uiTheme.space4 * 2
    radius: uiTheme.radiusWindow
    color: uiTheme.surface
    border.color: uiTheme.outline
    border.width: 1

    onVisibleChanged: if (visible) entrance.restart()

    ParallelAnimation {
        id: entrance
        NumberAnimation {
            target: root; property: "opacity"; from: 0; to: 1
            duration: root.uiTheme.normal; easing.type: root.uiTheme.easing
        }
        NumberAnimation {
            target: slide; property: "y"; from: 16; to: 0
            duration: root.uiTheme.pageSwitch; easing.type: root.uiTheme.easing
        }
    }
    transform: Translate { id: slide }

    // Clicks and wheel on the card must not reach the page below.
    MouseArea {
        anchors.fill: parent
        hoverEnabled: true
        onWheel: function(wheel) { wheel.accepted = true; }
    }

    ColumnLayout {
        id: content
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.top: parent.top
        anchors.margins: root.uiTheme.space4
        spacing: 0

        Text {
            Layout.bottomMargin: root.uiTheme.space3
            text: root.items.length === 1 ? "Recibido por AirDrop"
                                          : root.items.length + " elementos recibidos por AirDrop"
            color: root.uiTheme.text
            font.family: root.uiTheme.family
            font.pixelSize: root.uiTheme.title
            font.weight: Font.DemiBold
        }

        Repeater {
            model: root.items.slice(0, root.shownItems)

            ReceivedRow {
                required property string modelData
                theme: root.uiTheme
                item: modelData
            }
        }

        Text {
            visible: root.items.length > root.shownItems
            Layout.bottomMargin: root.uiTheme.space2
            text: "y " + (root.items.length - root.shownItems) + " más"
            color: root.uiTheme.textMuted
            font.family: root.uiTheme.family
            font.pixelSize: root.uiTheme.small
        }

        RowLayout {
            Layout.topMargin: root.uiTheme.space2
            Layout.alignment: Qt.AlignRight
            spacing: root.uiTheme.space2

            TextButton {
                theme: root.uiTheme
                text: "Abrir carpeta"
                onClicked: root.ctrl.open_local_path(root.ctrl.airdrop_download_dir)
            }
            TextButton {
                theme: root.uiTheme
                primary: true
                text: "Cerrar"
                onClicked: root.ctrl.airdrop_received_json = "[]"
            }
        }
    }
}
