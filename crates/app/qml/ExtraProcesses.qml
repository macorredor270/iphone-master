import QtQuick
import QtQuick.Layouts

ColumnLayout {
    id: root

    required property var uiTheme
    required property var ctrl
    property real room: 420
    property var processes: []
    property string kind: "apps"

    readonly property var shown: {
        var wanted = search.text.trim().toLowerCase();
        return processes.filter(p => (kind === "all" || p.app)
                                     && (wanted === "" || p.name.toLowerCase().includes(wanted) || String(p.pid) === wanted));
    }

    spacing: uiTheme.space4
    Component.onCompleted: list.start()

    property LabOp list: LabOp {
        ctrl: root.ctrl
        op: "processes"
        onFinished: function(value) { root.processes = value.processes; }
    }
    property LabOp kill: LabOp {
        ctrl: root.ctrl
        op: "kill"
        onFinished: root.list.start()
    }

    RowLayout {
        Layout.fillWidth: true
        spacing: root.uiTheme.space2

        Field {
            id: search
            theme: root.uiTheme
            Layout.fillWidth: true
            placeholderText: "Buscar proceso o PID"
        }
        TextButton {
            theme: root.uiTheme
            enabled: !root.list.running
            text: "Actualizar"
            onClicked: root.list.start()
        }
    }
    ChoiceRow {
        theme: root.uiTheme
        current: root.kind
        options: [{ value: "apps", label: "Apps" }, { value: "all", label: "Todos" }]
        onChosen: function(value) { root.kind = value; }
    }
    LabNote {
        theme: root.uiTheme
        op: root.list
        idle: root.shown.length + " procesos" + (root.kind === "all" ? ". Cerrar uno del sistema puede reiniciar la pantalla o el iPhone." : "")
    }
    LabNote { theme: root.uiTheme; op: root.kill }

    LabList {
        room: root.room - 60
        rows: root.shown

        delegate: ItemRow {
            id: row
            required property var modelData
            width: ListView.view.width
            theme: root.uiTheme
            label: modelData.name
            description: modelData.pid + " · " + modelData.path

            ConfirmButton {
                theme: root.uiTheme
                enabled: !root.kill.running
                text: "Cerrar"
                onConfirmed: root.kill.start({ pid: row.modelData.pid, name: row.modelData.name })
            }
        }
    }
}
