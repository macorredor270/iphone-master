import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

// Recovery mode, DFU, reinstalling iOS and factory reset.
SectionGroup {
    id: root

    required property var ctrl

    readonly property var recovery: {
        try { return ctrl.recovery_json !== "" ? JSON.parse(ctrl.recovery_json) : null; }
        catch (e) { return null; }
    }
    readonly property bool normal: ctrl.connected && ctrl.paired
    readonly property bool idle: !ctrl.maintenance_busy

    readonly property var actions: ({
        erase: {
            word: "BORRAR",
            title: "Borrar todo el contenido y los ajustes",
            text: "Se borran TODAS las fotos, apps, mensajes y cuentas del iPhone. No se puede deshacer. Haz antes una copia en Copias.\n\nSi Buscar está activado, después de borrarlo pedirá tu Apple ID y contraseña para activarlo."
        },
        restore: {
            word: "BORRAR",
            title: "Restaurar de fábrica con iOS nuevo",
            text: "Descarga el último iOS firmado por Apple (unos 10 GB), BORRA TODO el iPhone y lo instala desde cero. No se puede deshacer ni cancelar a medias.\n\nNo desconectes el cable ni cierres la app hasta que termine. Si Buscar está activado, pedirá tu Apple ID."
        },
        update: {
            word: "ACTUALIZAR",
            title: "Reinstalar iOS sin borrar",
            text: "Descarga el último iOS firmado por Apple (unos 10 GB) y lo reinstala conservando tus datos. Haz antes una copia: si algo falla a medias, puede que haya que borrar el iPhone.\n\nNo desconectes el cable ni cierres la app hasta que termine."
        }
    })

    function ask(name) {
        confirm.action = name;
        confirmField.text = "";
        confirm.open();
        confirmField.forceActiveFocus();
    }

    title: "Recuperación y restauración"
    note: recovery ? (recovery.mode === "dfu" ? "Modo DFU detectado" : "Modo recuperación detectado")
                   : (ctrl.connected ? "iOS en marcha" : "Sin dispositivo")

    RuledRow {
        theme: root.theme
        label: "Modo del iPhone"
        value: root.recovery ? (root.recovery.mode === "dfu" ? "DFU" : "Recuperación")
                             : (root.ctrl.connected ? "Normal" : "—")
        valueColor: root.recovery ? root.theme.warning : root.theme.textMuted
    }

    RuledRow {
        theme: root.theme
        visible: root.recovery !== null
        label: "Chip · placa · ECID"
        value: root.recovery ? (root.recovery.chip + " · " + root.recovery.board + " · " + root.recovery.ecid) : ""
        monospace: true
    }

    Repeater {
        model: [
            { label: "Modo recuperación", description: "Reinicia el iPhone para poder restaurarlo. No borra nada.",
              button: "Entrar", visible: root.recovery === null, enabled: root.normal, run: "enter" },
            { label: "Salir de recuperación", description: "Arranca iOS con normalidad.",
              button: "Salir", visible: root.recovery !== null && root.recovery.mode === "recovery", enabled: true, run: "leave" },
            { label: "Reinstalar iOS", description: "Último iOS, conservando tus datos.",
              button: "Reinstalar...", visible: true, enabled: root.normal || root.recovery !== null, run: "update" },
            { label: "Borrar contenido y ajustes", description: "Como en Ajustes del iPhone. Rápido, sin descargar nada.",
              button: "Borrar...", visible: root.recovery === null, enabled: root.normal, run: "erase", danger: true },
            { label: "Restaurar de fábrica", description: "Borra todo e instala el último iOS desde cero.",
              button: "Restaurar...", visible: true, enabled: root.normal || root.recovery !== null, run: "restore", danger: true }
        ]

        Item {
            id: actionRow
            required property var modelData
            visible: modelData.visible
            Layout.fillWidth: true
            implicitHeight: 54

            Rectangle { width: parent.width; height: 1; color: root.theme.line }

            RowLayout {
                anchors.fill: parent
                spacing: root.theme.space3

                ColumnLayout {
                    Layout.fillWidth: true
                    spacing: 2
                    Text {
                        text: actionRow.modelData.label
                        color: root.theme.text
                        font.family: root.theme.family
                        font.pixelSize: root.theme.body
                    }
                    Text {
                        Layout.fillWidth: true
                        text: actionRow.modelData.description
                        color: root.theme.textFaint
                        font.family: root.theme.family
                        font.pixelSize: root.theme.small
                        elide: Text.ElideRight
                    }
                }
                TextButton {
                    theme: root.theme
                    text: actionRow.modelData.button
                    destructive: actionRow.modelData.danger === true
                    enabled: actionRow.modelData.enabled && root.idle
                    onClicked: {
                        if (actionRow.modelData.run === "enter")
                            root.ctrl.enter_recovery();
                        else if (actionRow.modelData.run === "leave")
                            root.ctrl.leave_recovery();
                        else
                            root.ask(actionRow.modelData.run);
                    }
                }
            }
        }
    }

    RuledRow {
        theme: root.theme
        visible: root.ctrl.restoring
        label: "Progreso del paso actual"
        showMeter: true
        meterPercent: root.ctrl.restore_progress * 100
        value: Math.round(root.ctrl.restore_progress * 100) + "%"
    }

    Text {
        visible: root.ctrl.maintenance_status !== ""
        Layout.fillWidth: true
        Layout.topMargin: root.theme.space2
        text: root.ctrl.maintenance_status
        textFormat: Text.PlainText
        color: root.idle ? root.theme.textMuted : root.theme.warning
        font.family: root.theme.family
        font.pixelSize: root.theme.small
        wrapMode: Text.Wrap
    }

    Text {
        Layout.fillWidth: true
        Layout.topMargin: root.theme.space3
        text: "Entrar en DFU (iPhone 8 o posterior, solo se puede a mano y con el cable puesto): pulsa y suelta Vol +, pulsa y suelta Vol −, mantén el botón lateral hasta que la pantalla quede negra, mantén además Vol − durante 5 segundos, suelta el lateral y sigue con Vol − otros 10 segundos. La pantalla queda negra y aquí aparecerá DFU. Para salir: Vol +, Vol − y mantén el lateral hasta ver la manzana."
        color: root.theme.textFaint
        font.family: root.theme.family
        font.pixelSize: root.theme.small
        lineHeight: 1.35
        wrapMode: Text.Wrap
    }

    Popup {
        id: confirm
        property string action: "erase"
        readonly property var info: root.actions[action]
        readonly property bool ready: confirmField.text === info.word

        function accept() {
            if (!ready)
                return;
            if (action === "erase")
                root.ctrl.erase_device(confirmField.text);
            else
                root.ctrl.restore_ios(action === "restore", confirmField.text);
            close();
        }

        parent: Overlay.overlay
        anchors.centerIn: parent
        width: 460
        padding: root.theme.space6
        modal: true
        focus: true
        background: Rectangle {
            radius: root.theme.radiusWindow
            color: root.theme.surface
            border.color: root.theme.line
        }

        contentItem: ColumnLayout {
            spacing: root.theme.space4

            Text {
                Layout.fillWidth: true
                text: confirm.info.title
                color: root.theme.text
                font.family: root.theme.display
                font.pixelSize: root.theme.title
                font.weight: Font.DemiBold
                wrapMode: Text.Wrap
            }
            Text {
                Layout.fillWidth: true
                text: (root.ctrl.connected ? "Dispositivo: " + root.ctrl.device_name + "\n\n" : "") + confirm.info.text
                textFormat: Text.PlainText
                color: root.theme.textMuted
                font.family: root.theme.family
                font.pixelSize: root.theme.body
                lineHeight: 1.35
                wrapMode: Text.Wrap
            }
            Field {
                id: confirmField
                theme: root.theme
                Layout.fillWidth: true
                placeholderText: "Escribe " + confirm.info.word + " para continuar"
                onAccepted: confirm.accept()
            }
            RowLayout {
                Layout.fillWidth: true
                Item { Layout.fillWidth: true }
                TextButton {
                    theme: root.theme
                    text: "Cancelar"
                    onClicked: confirm.close()
                }
                TextButton {
                    theme: root.theme
                    destructive: true
                    enabled: confirm.ready
                    text: confirm.info.title
                    onClicked: confirm.accept()
                }
            }
        }
    }
}
