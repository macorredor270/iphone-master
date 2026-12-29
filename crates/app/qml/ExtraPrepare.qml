import QtQuick
import QtQuick.Layouts

ColumnLayout {
    id: root

    required property var uiTheme
    required property var ctrl
    property real room: 420
    property var state: null
    readonly property bool developer: state !== null && state.developer
    readonly property bool image: state !== null && state.image

    spacing: uiTheme.space4
    Component.onCompleted: status.start()

    property LabOp status: LabOp { ctrl: root.ctrl; op: "status"; onFinished: function(value) { root.state = value; } }
    property LabOp reveal: LabOp { ctrl: root.ctrl; op: "devmode" }
    property LabOp mount: LabOp { ctrl: root.ctrl; op: "mount"; onFinished: function(value) { root.state = value; } }

    RowLayout {
        Layout.fillWidth: true

        LabNote {
            theme: root.uiTheme
            op: root.status
            idle: root.state === null ? "Comprobando el iPhone..."
                  : root.developer && root.image ? "Listo: este iPhone ofrece " + root.state.services + " servicios."
                  : "Apps, pantalla de inicio, fallos y red ya funcionan. El resto necesita estos dos pasos."
        }
        TextButton {
            theme: root.uiTheme
            enabled: !root.status.running
            text: "Comprobar"
            onClicked: root.status.start()
        }
    }

    ColumnLayout {
        visible: root.state !== null
        Layout.fillWidth: true
        spacing: 0

        ItemRow {
            theme: root.uiTheme
            label: "1. Modo desarrollador"
            description: root.developer ? "Activado" : "Se activa en el iPhone: Ajustes → Privacidad y seguridad → Modo desarrollador"

            TextButton {
                theme: root.uiTheme
                visible: !root.developer
                enabled: !root.reveal.running
                text: "Mostrar el interruptor"
                onClicked: root.reveal.start()
            }
        }
        ItemRow {
            theme: root.uiTheme
            label: "2. Imagen de desarrollador"
            description: root.image ? "Montada" : "Se descarga una vez (20 MB, de github.com/doronz88/DeveloperDiskImage) y se monta tras cada reinicio"

            TextButton {
                theme: root.uiTheme
                visible: !root.image
                primary: true
                enabled: root.developer && !root.mount.running
                text: root.mount.running ? "Montando..." : "Descargar y montar"
                onClicked: root.mount.start()
            }
        }
    }
    LabNote { theme: root.uiTheme; op: root.reveal }
    LabNote { theme: root.uiTheme; op: root.mount }
    LabNote {
        visible: root.state !== null && !root.developer
        theme: root.uiTheme
        idle: "El modo desarrollador reduce la protección del iPhone frente a un ordenador en el que confíe. iOS te pedirá reiniciar y confirmar. Puedes quitarlo en el mismo sitio."
    }
}
