import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

ColumnLayout {
    id: root

    required property var uiTheme
    required property var ctrl
    property real room: 420
    property var values: null

    function set(key, value) {
        if (!change.running)
            change.start({ key: key, value: value });
    }

    spacing: uiTheme.space4
    Component.onCompleted: load.start()

    property LabOp load: LabOp {
        ctrl: root.ctrl
        op: "settings"
        onFinished: function(value) { root.values = value; }
    }
    property LabOp change: LabOp {
        ctrl: root.ctrl
        op: "set"
        onFinished: function(value) { root.values = value; }
    }

    LabNote { theme: root.uiTheme; op: root.load; idle: root.values ? "" : "Leyendo los ajustes..." }
    LabNote { theme: root.uiTheme; op: root.change }

    ColumnLayout {
        visible: root.values !== null
        Layout.fillWidth: true
        spacing: 0

        Repeater {
            model: [
                { key: "dark", label: "Modo oscuro", about: "" },
                { key: "borders", label: "Bordes de depuración", about: "Dibuja el contorno de cada elemento de la pantalla" },
                { key: "transparency", label: "Reducir transparencia", about: "" },
                { key: "motion", label: "Reducir movimiento", about: "" }
            ]

            ToggleRow {
                required property var modelData
                theme: root.uiTheme
                label: modelData.label
                description: modelData.about
                on: root.values !== null && root.values[modelData.key] === true
                onToggled: function(on) { root.set(modelData.key, on); }
            }
        }

        ItemRow {
            theme: root.uiTheme
            label: "Aumentar contraste"
            description: "iOS no dice si está activado"

            TextButton { theme: root.uiTheme; text: "Activar"; onClicked: root.set("contrast", true) }
            TextButton { theme: root.uiTheme; text: "Quitar"; onClicked: root.set("contrast", false) }
        }

        ItemRow {
            theme: root.uiTheme
            label: "Opacidad de Liquid Glass"
            description: Math.round(glass.value * 100) + " % · iOS no dice el valor actual"

            Slider {
                id: glass
                implicitWidth: 200
                from: 0
                to: 1
                value: 0.5
                onPressedChanged: if (!pressed) root.set("glass", value)
            }
        }

        ChoiceRow {
            theme: root.uiTheme
            label: "Tamaño del texto"
            current: root.values ? root.values.text : ""
            options: [
                { value: "extraSmall", label: "XS" }, { value: "small", label: "S" },
                { value: "medium", label: "M" }, { value: "large", label: "L" },
                { value: "extraLarge", label: "XL" }, { value: "extraExtraLarge", label: "XXL" },
                { value: "extraExtraExtraLarge", label: "XXXL" }
            ]
            onChosen: function(value) { root.set("text", value); }
        }

        ChoiceRow {
            theme: root.uiTheme
            label: "Filtro de color"
            current: root.values ? root.values.filter : ""
            options: [
                { value: "", label: "Ninguno" }, { value: "Grayscale", label: "Escala de grises" },
                { value: "Protanopia", label: "Protanopia" }, { value: "Deuteranopia", label: "Deuteranopia" },
                { value: "Tritanopia", label: "Tritanopia" }
            ]
            onChosen: function(value) { root.set("filter", value); }
        }
    }
}
