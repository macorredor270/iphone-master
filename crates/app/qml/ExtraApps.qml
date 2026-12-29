import QtQuick
import QtQuick.Layouts

ColumnLayout {
    id: root

    required property var uiTheme
    required property var ctrl
    property real room: 420
    readonly property bool working: jit.running
    property var apps: []
    property string kind: "all"
    property string jitApp: ""

    readonly property var shown: {
        var wanted = search.text.trim().toLowerCase();
        return apps.filter(function(app) {
            if (kind === "user" && app.system || kind === "system" && (!app.system || app.hidden)
                    || kind === "hidden" && !app.hidden || kind === "jit" && !app.jit)
                return false;
            return wanted === "" || app.name.toLowerCase().includes(wanted) || app.id.toLowerCase().includes(wanted);
        });
    }

    function describe(app) {
        var parts = [app.id];
        if (app.version !== "")
            parts.push(app.version);
        if (app.size > 0)
            parts.push((app.size / 1e6).toFixed(app.size < 1e7 ? 1 : 0) + " MB");
        return parts.join(" · ");
    }

    spacing: uiTheme.space4
    Component.onCompleted: list.start()

    property LabOp list: LabOp {
        ctrl: root.ctrl
        op: "apps"
        onReceived: function(value) { root.apps = value.apps; }
        onFinished: function(value) { root.apps = value.apps; }
    }
    property LabOp launch: LabOp { ctrl: root.ctrl; op: "launch" }
    property LabOp uninstall: LabOp {
        ctrl: root.ctrl
        op: "uninstall"
        onFinished: function(value) { root.apps = root.apps.filter(app => app.id !== value.id); }
    }
    property LabOp jit: LabOp { ctrl: root.ctrl; op: "jit" }

    RowLayout {
        Layout.fillWidth: true
        spacing: root.uiTheme.space2

        Field {
            id: search
            theme: root.uiTheme
            Layout.fillWidth: true
            placeholderText: "Buscar por nombre o identificador"
        }
        TextButton {
            theme: root.uiTheme
            enabled: !root.list.running
            text: root.list.running ? "Leyendo..." : "Actualizar"
            onClicked: root.list.start()
        }
    }

    ChoiceRow {
        theme: root.uiTheme
        current: root.kind
        options: [
            { value: "all", label: "Todas" },
            { value: "user", label: "Instaladas" },
            { value: "system", label: "De Apple" },
            { value: "hidden", label: "Ocultas" },
            { value: "jit", label: "Con JIT" }
        ]
        onChosen: function(value) { root.kind = value; }
    }

    LabNote {
        theme: root.uiTheme
        op: root.list
        idle: root.apps.length === 0 ? "Leyendo las apps del iPhone..."
              : root.shown.length + " apps" + (root.kind === "hidden"
                ? ". Forman parte de iOS: se pueden ver y abrir, pero no borrar. Algunas no muestran nada al abrirse." : "")
    }
    LabNote {
        visible: root.kind === "jit"
        theme: root.uiTheme
        idle: "iOS solo permite JIT en apps firmadas con tu cuenta de desarrollador. LiveContainer, con JIT, ejecuta otras .ipa sin instalarlas ni gastar el límite de tu cuenta. Hay que activarlo cada vez que abras la app."
    }
    LabNote { theme: root.uiTheme; op: root.launch }
    LabNote { theme: root.uiTheme; op: root.uninstall }

    RowLayout {
        visible: root.jit.running || root.jit.error !== "" || root.jit.message !== ""
        Layout.fillWidth: true

        LabNote {
            theme: root.uiTheme
            op: root.jit
            idle: "Activando JIT en " + root.jitApp + "..."
        }
        TextButton {
            theme: root.uiTheme
            visible: root.jit.running
            enabled: !root.jit.stopping
            text: "Desconectar JIT"
            onClicked: root.jit.stop()
        }
    }

    LabList {
        room: root.room - 90
        rows: root.shown

        delegate: ItemRow {
            id: row
            required property var modelData
            width: ListView.view.width
            theme: root.uiTheme
            label: modelData.name
            description: root.describe(modelData)
            picture: modelData.icon || ""

            TextButton {
                theme: root.uiTheme
                visible: row.modelData.jit
                enabled: !root.jit.running
                text: "Abrir con JIT"
                onClicked: {
                    root.jitApp = row.modelData.name;
                    root.jit.start({ id: row.modelData.id });
                }
            }
            TextButton {
                theme: root.uiTheme
                visible: row.modelData.launchable
                enabled: !root.launch.running
                text: "Abrir"
                onClicked: root.launch.start({ id: row.modelData.id })
            }
            ConfirmButton {
                theme: root.uiTheme
                visible: !row.modelData.hidden
                enabled: !root.uninstall.running
                text: "Borrar"
                question: "Borrar con sus datos"
                onConfirmed: root.uninstall.start({ id: row.modelData.id })
            }
        }
    }
}
