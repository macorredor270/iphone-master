import QtQuick
import QtQuick.Layouts

ColumnLayout {
    id: root

    required property var uiTheme
    required property var ctrl
    property real room: 420
    property var reports: []

    spacing: uiTheme.space4
    Component.onCompleted: list.start()

    property LabOp list: LabOp {
        ctrl: root.ctrl
        op: "crashes"
        onFinished: function(value) { root.reports = value.reports; }
    }
    property LabOp copy: LabOp {
        ctrl: root.ctrl
        op: "crash"
        onFinished: function(value) { Qt.openUrlExternally("file://" + value.path.split("/").map(encodeURIComponent).join("/")); }
    }

    RowLayout {
        Layout.fillWidth: true

        LabNote {
            theme: root.uiTheme
            op: root.list
            idle: root.list.running ? "Leyendo los informes..." : root.reports.length === 0 ? "No hay informes: nada se ha cerrado solo." : root.reports.length + " informes"
        }
        TextButton {
            theme: root.uiTheme
            enabled: !root.list.running
            text: "Actualizar"
            onClicked: root.list.start()
        }
    }
    LabNote { theme: root.uiTheme; op: root.copy }

    LabList {
        room: root.room
        rows: root.reports

        delegate: ItemRow {
            id: row
            required property var modelData
            width: ListView.view.width
            theme: root.uiTheme
            label: modelData.memory ? "Falta de memoria" : modelData.process
            description: modelData.date

            TextButton {
                theme: root.uiTheme
                enabled: !root.copy.running
                text: "Abrir"
                onClicked: root.copy.start({ name: row.modelData.file })
            }
        }
    }
}
