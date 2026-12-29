import QtQuick
import QtQuick.Layouts

ColumnLayout {
    id: root

    required property var uiTheme
    required property var ctrl
    property real room: 420
    readonly property bool working: net.running
    property var servers: []

    readonly property var shown: {
        var wanted = search.text.trim().toLowerCase();
        return servers.filter(s => wanted === "" || s.host.toLowerCase().includes(wanted) || s.process.toLowerCase().includes(wanted));
    }

    function amount(bytes) {
        return bytes < 1e3 ? bytes + " B" : bytes < 1e6 ? (bytes / 1e3).toFixed(0) + " kB" : (bytes / 1e6).toFixed(1) + " MB";
    }

    spacing: uiTheme.space4
    Component.onCompleted: net.start()

    property LabOp net: LabOp {
        ctrl: root.ctrl
        op: "net"
        onReceived: function(value) { if (value.rows) root.servers = value.rows; }
    }

    RowLayout {
        Layout.fillWidth: true
        spacing: root.uiTheme.space2

        Field {
            id: search
            theme: root.uiTheme
            Layout.fillWidth: true
            placeholderText: "Filtrar por app o servidor"
        }
        TextButton {
            theme: root.uiTheme
            enabled: !root.net.stopping
            text: root.net.running ? "Parar" : "Iniciar"
            onClicked: root.net.running ? root.net.stop() : root.net.start()
        }
    }
    LabNote {
        theme: root.uiTheme
        op: root.net
        idle: "Solo se ven direcciones y cantidades, nunca el contenido. El nombre del servidor aparece en las conexiones nuevas; las ya abiertas muestran su IP."
    }

    LabList {
        room: root.room - 30
        rows: root.shown

        delegate: ItemRow {
            id: row
            required property var modelData
            width: ListView.view.width
            theme: root.uiTheme
            label: modelData.host
            description: modelData.process

            Text {
                text: root.amount(row.modelData.bytes)
                color: root.uiTheme.textMuted
                font.family: root.uiTheme.family
                font.pixelSize: root.uiTheme.small
                font.features: root.uiTheme.tabular
            }
        }
    }
}
