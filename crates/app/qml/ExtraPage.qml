import QtQuick
import QtQuick.Layouts

// Index of everything a trusted computer can do; each entry opens its own section.
ColumnLayout {
    id: root

    required property var uiTheme
    required property var ctrl
    property real availableHeight: 600
    property string section: ""
    property var working: ({})

    signal pageRequested(string page)

    readonly property var groups: [
        { title: "Apps", rows: [
            { id: "apps", file: "ExtraApps", label: "Todas las apps", about: "También las ocultas del sistema: abrir, borrar y activar JIT" },
            { id: "processes", file: "ExtraProcesses", label: "Procesos", about: "Todo lo que se está ejecutando; cierra lo que quieras" },
            { id: "home", file: "ExtraHome", label: "Pantalla de inicio", about: "Mueve iconos, guarda la distribución y recupérala" }
        ] },
        { title: "Control", rows: [
            { id: "ai", file: "ExtraChat", label: "Apple Intelligence", about: "Habla con el modelo que funciona dentro del iPhone" },
            { id: "clipboard", file: "ExtraClipboard", label: "Portapapeles compartido", about: "Copia en uno y pega en el otro, texto e imágenes" },
            { id: "gps", file: "ExtraLocation", label: "Ubicación simulada", about: "Elige en el mapa dónde cree estar el iPhone" },
            { id: "settings", file: "ExtraSettings", label: "Ajustes ocultos", about: "Liquid Glass, bordes de depuración, filtros de color, texto" },
            { id: "conditions", file: "ExtraConditions", label: "Mala red y calor", about: "Simula 2G, pérdidas de red o un iPhone caliente" }
        ] },
        { title: "Vigilar", rows: [
            { id: "monitor", file: "ExtraMonitor", label: "Monitor en vivo", about: "CPU, memoria, FPS y energía de cada proceso" },
            { id: "net", file: "ExtraNetwork", label: "Vigilante de red", about: "Con qué servidores habla cada app" },
            { id: "crashes", file: "ExtraCrashes", label: "Informes de fallos", about: "Qué se ha cerrado solo, cuándo y por qué" },
            { id: "watch", page: "overview", label: "Apple Watch", about: "Sus datos están en Resumen, en el informe completo" }
        ] },
        { title: "Más", rows: [
            { id: "received", file: "ExtraReceived", offline: true, label: "Archivos recibidos", about: "Lo que te ha llegado por AirDrop" },
            { id: "prepare", file: "ExtraPrepare", label: "Preparar iPhone", about: "Modo desarrollador e imagen de Xcode, para que funcione todo lo anterior" }
        ] }
    ]
    readonly property var sections: groups.reduce((all, group) => all.concat(group.rows), []).filter(row => row.file)
    readonly property var current: sections.find(row => row.id === section) || null

    function setWorking(id, on) {
        var next = Object.assign({}, working);
        next[id] = on;
        working = next;
    }

    Layout.fillWidth: true
    spacing: uiTheme.space6

    RowLayout {
        Layout.fillWidth: true
        spacing: root.uiTheme.space4

        TextButton {
            theme: root.uiTheme
            visible: root.current !== null
            Layout.alignment: Qt.AlignTop
            text: "‹ Extra"
            onClicked: root.section = ""
        }

        ColumnLayout {
            Layout.fillWidth: true
            spacing: root.uiTheme.space1

            Text {
                text: root.current ? root.current.label : "Extra"
                color: root.uiTheme.text
                font.family: root.uiTheme.display
                font.pixelSize: root.uiTheme.page
                font.weight: Font.DemiBold
            }
            Text {
                Layout.fillWidth: true
                text: root.current ? root.current.about : "Todo lo que permite un iPhone sin jailbreak."
                color: root.uiTheme.textMuted
                font.family: root.uiTheme.family
                font.pixelSize: root.uiTheme.body
                wrapMode: Text.Wrap
            }
        }
    }

    Repeater {
        model: root.groups

        SectionGroup {
            id: group
            required property var modelData
            visible: root.current === null
            theme: root.uiTheme
            title: modelData.title

            Repeater {
                model: group.modelData.rows

                ItemRow {
                    id: entry
                    required property var modelData
                    theme: root.uiTheme
                    label: modelData.label
                    description: modelData.about
                    clickable: true
                    Accessible.role: Accessible.Button
                    Accessible.name: label
                    onClicked: modelData.page ? root.pageRequested(modelData.page) : root.section = modelData.id

                    Text {
                        visible: root.working[entry.modelData.id] === true
                        text: "Activo"
                        color: root.uiTheme.positive
                        font.family: root.uiTheme.family
                        font.pixelSize: root.uiTheme.small
                    }
                    Text {
                        text: "›"
                        color: root.uiTheme.textFaint
                        font.family: root.uiTheme.family
                        font.pixelSize: root.uiTheme.page
                    }
                }
            }
        }
    }

    Text {
        visible: root.current !== null && !root.current.offline && !root.ctrl.connected
        text: "Conecta un iPhone por USB para usar esta sección."
        color: root.uiTheme.textMuted
        font.family: root.uiTheme.family
        font.pixelSize: root.uiTheme.body
    }

    // A section stays loaded once opened, so what it does goes on in the background. It is made
    // again for another phone.
    Repeater {
        model: root.sections

        Loader {
            id: loader
            required property var modelData
            readonly property bool open: root.section === modelData.id
            property bool visited: false
            readonly property string phone: modelData.offline ? "any" : root.ctrl.connected ? root.ctrl.udid : ""
            readonly property bool busy: item !== null && item.working === true

            function load() {
                source = "";
                if (visited && phone !== "" && phone !== "—")
                    setSource(modelData.file + ".qml", {
                        uiTheme: root.uiTheme,
                        ctrl: root.ctrl,
                        room: Qt.binding(() => root.availableHeight - 240)
                    });
            }

            Layout.fillWidth: true
            visible: open && item !== null
            onOpenChanged: {
                if (open && !visited) {
                    visited = true;
                    load();
                }
            }
            onPhoneChanged: load()
            onBusyChanged: root.setWorking(modelData.id, busy)
        }
    }
}
