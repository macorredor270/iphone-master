import QtQuick
import QtQuick.Layouts

// Card over any page: a request waiting for an answer, or the files being sent.
Rectangle {
    id: root

    required property var uiTheme
    required property var ctrl

    readonly property var offer: ctrl.airdrop_incoming_json !== "" ? JSON.parse(ctrl.airdrop_incoming_json) : null
    readonly property var sends: JSON.parse(ctrl.airdrop_sends_json)

    visible: offer !== null || sends.length > 0
    width: 360
    height: content.implicitHeight + uiTheme.space4 * 2
    radius: uiTheme.radiusWindow
    color: uiTheme.surface
    border.color: uiTheme.outline
    border.width: 1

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
        spacing: root.uiTheme.space2

        Text {
            visible: root.offer !== null
            Layout.fillWidth: true
            text: root.offer ? root.offer.sender_name + " quiere enviarte" : ""
            textFormat: Text.PlainText
            color: root.uiTheme.text
            font.family: root.uiTheme.family
            font.pixelSize: root.uiTheme.title
            font.weight: Font.DemiBold
            elide: Text.ElideRight
        }
        Text {
            visible: root.offer !== null
            Layout.fillWidth: true
            text: root.offer ? root.offer.files.join(", ") : ""
            textFormat: Text.PlainText
            color: root.uiTheme.textMuted
            font.family: root.uiTheme.family
            font.pixelSize: root.uiTheme.small
            elide: Text.ElideRight
            maximumLineCount: 3
            wrapMode: Text.Wrap
        }
        RowLayout {
            visible: root.offer !== null
            Layout.alignment: Qt.AlignRight
            spacing: root.uiTheme.space2

            TextButton {
                theme: root.uiTheme
                destructive: true
                text: "Rechazar"
                onClicked: root.ctrl.airdrop_decline()
            }
            TextButton {
                theme: root.uiTheme
                primary: true
                text: "Aceptar"
                onClicked: root.ctrl.airdrop_accept()
            }
        }

        Repeater {
            model: root.sends

            ColumnLayout {
                id: send
                required property var modelData
                Layout.fillWidth: true
                spacing: root.uiTheme.space1

                RowLayout {
                    Layout.fillWidth: true
                    spacing: root.uiTheme.space3

                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 2

                        Text {
                            Layout.fillWidth: true
                            text: send.modelData.what + " → " + send.modelData.peer
                            textFormat: Text.PlainText
                            color: root.uiTheme.text
                            font.family: root.uiTheme.family
                            font.pixelSize: root.uiTheme.body
                            elide: Text.ElideMiddle
                        }
                        Text {
                            Layout.fillWidth: true
                            text: send.modelData.state
                            textFormat: Text.PlainText
                            color: root.uiTheme.textMuted
                            font.family: root.uiTheme.family
                            font.pixelSize: root.uiTheme.small
                            font.features: root.uiTheme.tabular
                            wrapMode: Text.Wrap
                        }
                    }
                    TextButton {
                        theme: root.uiTheme
                        destructive: !send.modelData.finished
                        text: send.modelData.finished ? "Cerrar" : "Cancelar"
                        onClicked: root.ctrl.airdrop_cancel_send(send.modelData.id)
                    }
                }
                Meter {
                    visible: !send.modelData.finished
                    theme: root.uiTheme
                    Layout.fillWidth: true
                    percent: send.modelData.percent
                    fillColor: root.uiTheme.text
                }
            }
        }
    }
}
