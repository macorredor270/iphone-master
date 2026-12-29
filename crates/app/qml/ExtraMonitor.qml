import QtQuick
import QtQuick.Layouts

ColumnLayout {
    id: root

    required property var uiTheme
    required property var ctrl
    property real room: 420
    readonly property bool working: monitor.running
    property var processes: []

    spacing: uiTheme.space4
    Component.onCompleted: monitor.start()

    property LabOp monitor: LabOp {
        ctrl: root.ctrl
        op: "monitor"
        onReceived: function(value) {
            if (value.processes)
                root.processes = value.processes;
            if (value.cpu !== undefined) {
                cpu.value = Math.round(value.cpu) + " %";
                cpu.add(value.cpu);
            }
            if (value.memory !== undefined) {
                memory.ceiling = value.memory_total;
                memory.value = (value.memory / 1e9).toFixed(1) + " de " + (value.memory_total / 1e9).toFixed(1) + " GB";
                memory.add(value.memory);
            }
            if (value.fps !== undefined) {
                fps.value = String(Math.round(value.fps));
                fps.add(value.fps);
            }
        }
    }

    RowLayout {
        Layout.fillWidth: true

        LabNote {
            theme: root.uiTheme
            op: root.monitor
            idle: root.monitor.running ? "Cada segundo. El 100 % de CPU es un núcleo entero." : "Parado"
        }
        TextButton {
            theme: root.uiTheme
            enabled: !root.monitor.stopping
            text: root.monitor.running ? "Parar" : "Iniciar"
            onClicked: root.monitor.running ? root.monitor.stop() : root.monitor.start()
        }
    }

    RowLayout {
        Layout.fillWidth: true
        spacing: root.uiTheme.space6
        uniformCellSizes: true

        Spark { id: cpu; theme: root.uiTheme; label: "CPU"; ceiling: 100 }
        Spark { id: memory; theme: root.uiTheme; label: "Memoria" }
        Spark { id: fps; theme: root.uiTheme; label: "FPS"; ceiling: 120 }
    }

    LabList {
        room: root.room - 130
        rows: root.processes

        delegate: ItemRow {
            id: row
            required property var modelData
            width: ListView.view.width
            implicitHeight: 34
            theme: root.uiTheme
            label: modelData.name

            Repeater {
                model: [row.modelData.cpu.toFixed(1) + " % CPU",
                        (row.modelData.memory / 1e6).toFixed(0) + " MB",
                        row.modelData.energy.toFixed(1) + " energía"]

                Text {
                    required property string modelData
                    Layout.preferredWidth: 96
                    horizontalAlignment: Text.AlignRight
                    text: modelData
                    color: root.uiTheme.textMuted
                    font.family: root.uiTheme.family
                    font.pixelSize: root.uiTheme.small
                    font.features: root.uiTheme.tabular
                }
            }
        }
    }
}
