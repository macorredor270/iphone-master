import QtQuick
import QtQuick.Layouts

ColumnLayout {
    id: root

    required property var uiTheme
    required property var ctrl
    property real room: 420
    readonly property bool working: share.running
    property var copied: []

    spacing: uiTheme.space4

    property LabOp share: LabOp {
        ctrl: root.ctrl
        op: "clipboard"
        onReceived: function(value) {
            if (value.from)
                root.copied = [value].concat(root.copied).slice(0, 30);
        }
    }

    ToggleRow {
        theme: root.uiTheme
        label: "Compartir portapapeles"
        description: "Lo que copies a partir de ahora se podrá pegar en el otro. Las contraseñas de tu gestor no se comparten."
        on: root.share.running && !root.share.stopping
        onToggled: function(on) { on ? root.share.start() : root.share.stop(); }
    }
    LabNote { theme: root.uiTheme; op: root.share }

    LabList {
        room: root.room - 60
        rows: root.copied

        delegate: ItemRow {
            required property var modelData
            width: ListView.view.width
            theme: root.uiTheme
            label: modelData.text.replace(/\s+/g, " ")
            description: modelData.from
        }
    }
}
