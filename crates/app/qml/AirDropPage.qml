import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import QtQuick.Dialogs

ColumnLayout {
    id: root

    required property var uiTheme
    required property var ctrl
    signal copyRequested(string text)

    property var pendingPeer: null
    property var peersList: {
        try { return JSON.parse(root.ctrl.airdrop_peers_json || "[]"); }
        catch (e) { return []; }
    }
    // Dropped on the window, waiting for a destination.
    property var pendingFiles: []

    function sendTo(peer, urls) {
        root.ctrl.airdrop_send(peer.id, peer.name, JSON.stringify(urls));
        pendingFiles = [];
    }

    Layout.fillWidth: true
    spacing: uiTheme.space6

    FileDialog {
        id: sendFileDialog
        title: "Elegir archivos para enviar por AirDrop"
        fileMode: FileDialog.OpenFiles
        onAccepted: root.sendTo(root.pendingPeer, selectedFiles.map(String))
    }

    // Header
    RowLayout {
        Layout.fillWidth: true
        spacing: root.uiTheme.space4

        ColumnLayout {
            Layout.fillWidth: true
            spacing: root.uiTheme.space1

            Text {
                text: "AirDrop"
                color: root.uiTheme.text
                font.family: root.uiTheme.display
                font.pixelSize: root.uiTheme.page
                font.weight: Font.DemiBold
            }

            Text {
                Layout.fillWidth: true
                text: root.ctrl.airdrop_status
                color: root.uiTheme.textMuted
                font.family: root.uiTheme.family
                font.pixelSize: root.uiTheme.body
                wrapMode: Text.Wrap
            }
        }

        RowLayout {
            Layout.alignment: Qt.AlignTop
            spacing: root.uiTheme.space2

            TextButton {
                theme: root.uiTheme
                text: "Comprobar"
                onClicked: root.ctrl.airdrop_probe()
            }

            TextButton {
                theme: root.uiTheme
                primary: !root.ctrl.airdrop_running
                destructive: root.ctrl.airdrop_running
                text: root.ctrl.airdrop_running ? "Desactivar" : "Hacer visible"
                onClicked: {
                    if (root.ctrl.airdrop_running)
                        root.ctrl.stop_airdrop();
                    else
                        root.ctrl.start_airdrop(nameInput.text.trim());
                }
            }
        }
    }

    // Identity configuration
    SectionGroup {
        theme: root.uiTheme
        title: "Identidad anunciada"
        note: "En el iPhone: AirDrop → Todos durante 10 minutos"

        Item {
            Layout.fillWidth: true
            implicitHeight: root.uiTheme.row

            Rectangle { width: parent.width; height: 1; color: root.uiTheme.line }

            RowLayout {
                anchors.fill: parent
                spacing: root.uiTheme.space4

                Text {
                    Layout.fillWidth: true
                    text: "Nombre en el radar"
                    color: root.uiTheme.text
                    font.family: root.uiTheme.family
                    font.pixelSize: root.uiTheme.body
                }

                Rectangle {
                    Layout.preferredWidth: 210
                    height: root.uiTheme.controlHeight
                    radius: root.uiTheme.radiusControl
                    color: root.uiTheme.sidebar
                    border.color: nameInput.activeFocus ? root.uiTheme.outline : root.uiTheme.line

                    TextInput {
                        id: nameInput
                        anchors.fill: parent
                        anchors.leftMargin: 10
                        anchors.rightMargin: 10
                        verticalAlignment: TextInput.AlignVCenter
                        text: root.ctrl.airdrop_name
                        color: root.uiTheme.text
                        font.family: root.uiTheme.family
                        font.pixelSize: root.uiTheme.body
                        clip: true
                    }
                }
            }
        }
    }

    // Link diagnostics
    SectionGroup {
        theme: root.uiTheme
        title: "Estado"

        RuledRow {
            theme: root.uiTheme
            label: "AirDrop en este equipo"
            value: root.ctrl.airdrop_ready ? "Disponible" : "No disponible"
            valueColor: root.ctrl.airdrop_ready ? root.uiTheme.positive : root.uiTheme.warning
        }

        Text {
            Layout.fillWidth: true
            Layout.bottomMargin: root.uiTheme.space3
            text: root.ctrl.airdrop_check
            color: root.uiTheme.textMuted
            font.family: root.uiTheme.family
            font.pixelSize: root.uiTheme.small
            wrapMode: Text.Wrap
        }

        RuledRow {
            theme: root.uiTheme
            label: "Carpeta de descargas AirDrop"
            value: root.ctrl.airdrop_download_dir
            monospace: true
            copyable: true
            onCopyRequested: function(t) { root.copyRequested(t); }
        }

        Item {
            Layout.fillWidth: true
            implicitHeight: root.uiTheme.row
            Rectangle { width: parent.width; height: 1; color: root.uiTheme.line }
            RowLayout {
                anchors.fill: parent
                Text {
                    Layout.fillWidth: true
                    text: "Archivos recibidos por AirDrop"
                    color: root.uiTheme.textMuted
                    font.family: root.uiTheme.family
                    font.pixelSize: root.uiTheme.small
                }
                TextButton {
                    theme: root.uiTheme
                    text: "Abrir carpeta"
                    onClicked: root.ctrl.open_local_path(root.ctrl.airdrop_download_dir)
                }
            }
        }
    }

    // Discovered nearby Apple devices
    SectionGroup {
        theme: root.uiTheme
        title: "Dispositivos cercanos"
        note: root.peersList.length + " detectados"

        TextButton {
            theme: root.uiTheme
            Layout.alignment: Qt.AlignRight
            visible: root.ctrl.airdrop_running
            enabled: !root.ctrl.airdrop_browsing
            text: root.ctrl.airdrop_browsing ? "Buscando..." : "Buscar"
            onClicked: root.ctrl.airdrop_browse()
        }

        RowLayout {
            visible: root.pendingFiles.length > 0
            Layout.fillWidth: true
            Layout.bottomMargin: root.uiTheme.space3

            Text {
                Layout.fillWidth: true
                text: root.pendingFiles.length === 1 ? "Elige a quién enviar el archivo"
                                                     : "Elige a quién enviar los " + root.pendingFiles.length + " archivos"
                color: root.uiTheme.text
                font.family: root.uiTheme.family
                font.pixelSize: root.uiTheme.body
            }
            TextButton {
                theme: root.uiTheme
                text: "Descartar"
                onClicked: root.pendingFiles = []
            }
        }

        Item {
            visible: root.peersList.length === 0
            Layout.fillWidth: true
            implicitHeight: 88

            Rectangle { width: parent.width; height: 1; color: root.uiTheme.line }

            Text {
                anchors.centerIn: parent
                horizontalAlignment: Text.AlignHCenter
                text: root.ctrl.airdrop_running
                      ? "Abre AirDrop en tu iPhone (Todos durante 10 minutos) y pulsa Buscar."
                      : "Pulsa Hacer visible para poder buscar iPhones cercanos."
                color: root.uiTheme.textMuted
                font.family: root.uiTheme.family
                font.pixelSize: root.uiTheme.small
                wrapMode: Text.Wrap
                width: parent.width - 32
            }
        }

        Repeater {
            model: root.peersList

            Item {
                id: peerRow
                required property var modelData
                Layout.fillWidth: true
                implicitHeight: 54

                Rectangle { width: parent.width; height: 1; color: root.uiTheme.line }

                RowLayout {
                    anchors.fill: parent
                    spacing: root.uiTheme.space3

                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 2

                        Text {
                            text: peerRow.modelData.name
                            color: root.uiTheme.text
                            font.family: root.uiTheme.family
                            font.pixelSize: root.uiTheme.body
                            font.weight: Font.DemiBold
                        }

                        Text {
                            text: peerRow.modelData.address
                            color: root.uiTheme.textFaint
                            font.family: root.uiTheme.mono
                            font.pixelSize: 11
                        }
                    }

                    TextButton {
                        theme: root.uiTheme
                        primary: true
                        text: root.pendingFiles.length > 0 ? "Enviar aquí" : "Enviar archivos"
                        onClicked: {
                            if (root.pendingFiles.length > 0) {
                                root.sendTo(peerRow.modelData, root.pendingFiles);
                                return;
                            }
                            root.pendingPeer = peerRow.modelData;
                            sendFileDialog.open();
                        }
                    }
                }
            }
        }
    }
}
