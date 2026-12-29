import QtQuick
import QtQuick.Layouts

ColumnLayout {
    id: root

    required property var uiTheme
    required property var ctrl
    property real room: 420
    readonly property bool working: active !== ""
    property string active: ""
    property var profiles: []

    readonly property var names: ({ SlowNetworkCondition: "Red", ThermalCondition: "Temperatura" })

    // Profiles describe themselves as "Name: value" lines; the first one names them.
    function title(profile) {
        var lines = profile.about.split("\n");
        return lines[0].startsWith("Name: ") ? lines[0].slice(6).replace(" Scenario", "") : lines[0];
    }

    readonly property var details: ({ "Downlink Bandwidth": "Bajada", "Uplink Bandwidth": "subida",
                                      "Downlink Latency": "espera", "Downlink Packet Loss Ratio": "pérdida" })
    function detail(profile) {
        var lines = profile.about.split("\n").slice(1);
        var known = lines.map(line => line.split(": ")).filter(parts => details[parts[0]]);
        return (known.length > 0 ? known.map(parts => details[parts[0]] + " " + parts[1]) : lines).join(" · ");
    }

    spacing: uiTheme.space4
    Component.onCompleted: conditions.start()

    property LabOp conditions: LabOp {
        ctrl: root.ctrl
        op: "conditions"
        onReceived: function(value) {
            if (value.groups) {
                root.profiles = value.groups.reduce((all, group) => all.concat(group.profiles.map(
                    profile => ({ group: group.id, id: profile.id, about: profile.about }))), []);
            } else if (value.active !== undefined) {
                root.active = value.active;
            }
        }
        onRunningChanged: if (!running) root.active = ""
    }

    RowLayout {
        Layout.fillWidth: true

        LabNote {
            theme: root.uiTheme
            op: root.conditions
            idle: root.active !== "" ? "Simulando. El iPhone vuelve a la normalidad al quitarlo o al soltar el cable."
                                     : "El iPhone se comporta como si estuviera así de verdad, en todas las apps."
        }
        TextButton {
            theme: root.uiTheme
            visible: !root.conditions.running
            text: "Reintentar"
            onClicked: root.conditions.start()
        }
        TextButton {
            theme: root.uiTheme
            visible: root.active !== ""
            destructive: true
            text: "Quitar"
            onClicked: root.conditions.send({ group: "", profile: "" })
        }
    }

    LabList {
        room: root.room
        rows: root.profiles

        delegate: ItemRow {
            id: row
            required property var modelData
            width: ListView.view.width
            theme: root.uiTheme
            label: (root.names[modelData.group] || modelData.group) + " · " + root.title(modelData)
            description: root.detail(modelData)

            TextButton {
                theme: root.uiTheme
                primary: root.active === row.modelData.id
                text: root.active === row.modelData.id ? "Activo" : "Simular"
                onClicked: root.conditions.send({ group: row.modelData.group, profile: row.modelData.id })
            }
        }
    }
}
