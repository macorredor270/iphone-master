import QtQuick
import QtQuick.Layouts

ColumnLayout {
    id: root

    required property var uiTheme
    required property var ctrl
    property real room: 420
    property var pages: []
    property var saved: []
    property var picked: null
    readonly property bool busy: read.running || move.running || save.running || restore.running

    function show(value) {
        picked = null;
        pages = value.pages;
        saved = value.saved;
    }
    function press(page, index, icon) {
        if (busy)
            return;
        if (picked === null) {
            if (icon)
                picked = { page: page, index: index, icon: icon };
        } else if (picked.page === page && picked.index === index) {
            picked = null;
        } else {
            move.start({ id: picked.icon.id, name: picked.icon.name, from: [picked.page, picked.index], to: [page, index] });
        }
    }

    spacing: uiTheme.space4
    Component.onCompleted: read.start()

    property LabOp read: LabOp { ctrl: root.ctrl; op: "home"; onFinished: function(value) { root.show(value); } }
    property LabOp move: LabOp { ctrl: root.ctrl; op: "home_move"; onFinished: function(value) { root.show(value); } }
    property LabOp save: LabOp { ctrl: root.ctrl; op: "home_save"; onFinished: function(value) { root.show(value); } }
    property LabOp restore: LabOp { ctrl: root.ctrl; op: "home_restore"; onFinished: function(value) { root.show(value); } }

    RowLayout {
        Layout.fillWidth: true
        spacing: root.uiTheme.space2

        LabNote {
            theme: root.uiTheme
            op: root.read
            idle: root.move.running || root.restore.running ? "Cambiando la pantalla de inicio..."
                  : root.picked ? "Pulsa dónde quieres poner «" + (root.picked.icon.name || "Widget") + "»"
                  : "Pulsa un icono y después su nuevo sitio. Antes del primer cambio se guarda una copia."
        }
        TextButton { theme: root.uiTheme; enabled: !root.busy; text: "Actualizar"; onClicked: root.read.start() }
        TextButton { theme: root.uiTheme; enabled: !root.busy && root.pages.length > 0; text: "Guardar copia"; onClicked: root.save.start() }
    }
    LabNote { theme: root.uiTheme; op: root.move }
    LabNote { theme: root.uiTheme; op: root.save }
    LabNote { theme: root.uiTheme; op: root.restore }

    Repeater {
        model: root.pages

        SectionGroup {
            id: page
            required property var modelData
            required property int index
            theme: root.uiTheme
            title: index === 0 ? "Dock" : "Página " + index
            note: String(modelData.length)

            Flow {
                Layout.fillWidth: true
                spacing: root.uiTheme.space2

                Repeater {
                    // The last place, empty, is the end of the page.
                    model: page.modelData.concat([null])

                    Rectangle {
                        id: cell
                        required property var modelData
                        required property int index
                        readonly property bool chosen: root.picked !== null && root.picked.page === page.index && root.picked.index === index
                        visible: modelData !== null || root.picked !== null
                        width: 78
                        height: 78
                        radius: root.uiTheme.radiusMenu
                        color: chosen ? root.uiTheme.track : mouse.containsMouse ? root.uiTheme.pressed : root.uiTheme.sidebar
                        border.color: chosen ? root.uiTheme.outline : root.uiTheme.line

                        Column {
                            anchors.centerIn: parent
                            spacing: 6

                            Image {
                                anchors.horizontalCenter: parent.horizontalCenter
                                visible: cell.modelData !== null && cell.modelData.icon !== ""
                                source: visible ? "file://" + cell.modelData.icon.split("/").map(encodeURIComponent).join("/") : ""
                                sourceSize.width: 72
                                sourceSize.height: 72
                                width: 36
                                height: 36
                                asynchronous: true
                            }
                            Text {
                                anchors.horizontalCenter: parent.horizontalCenter
                                width: 70
                                horizontalAlignment: Text.AlignHCenter
                                text: !cell.modelData ? "Aquí"
                                      : cell.modelData.folder && cell.modelData.count > 0 ? (cell.modelData.name || "Carpeta") + " (" + cell.modelData.count + ")"
                                      : cell.modelData.name || "Widget"
                                textFormat: Text.PlainText
                                color: root.uiTheme.textMuted
                                font.family: root.uiTheme.family
                                font.pixelSize: 11
                                elide: Text.ElideRight
                            }
                        }
                        MouseArea {
                            id: mouse
                            anchors.fill: parent
                            hoverEnabled: true
                            cursorShape: Qt.PointingHandCursor
                            onClicked: root.press(page.index, cell.index, cell.modelData)
                        }
                    }
                }
            }
        }
    }

    SectionGroup {
        visible: root.saved.length > 0
        theme: root.uiTheme
        title: "Copias guardadas"

        Repeater {
            model: root.saved

            ItemRow {
                id: copy
                required property string modelData
                theme: root.uiTheme
                label: modelData.replace(".plist", "").replace(/(\d\d)\.(\d\d)\.(\d\d)$/, "$1:$2:$3")

                ConfirmButton {
                    theme: root.uiTheme
                    enabled: !root.busy
                    text: "Restaurar"
                    question: "Reemplazar la actual"
                    onConfirmed: root.restore.start({ file: copy.modelData })
                }
            }
        }
    }
}
