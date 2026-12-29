import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import QtQuick.Dialogs

ColumnLayout {
    id: root

    required property var uiTheme
    required property var ctrl

    property string pendingDownloadPath: ""
    property bool showMkdirBar: false
    property var fileItems: {
        try {
            return JSON.parse(root.ctrl.files_json || "[]");
        } catch (e) {
            return [];
        }
    }
    property var appItems: {
        try {
            return JSON.parse(root.ctrl.sharing_apps_json || "[]");
        } catch (e) {
            return [];
        }
    }

    Layout.fillWidth: true
    spacing: uiTheme.space6

    FolderDialog {
        id: downloadDirDialog
        title: "Elegir carpeta de destino"
        onAccepted: {
            if (root.pendingDownloadPath !== "") {
                root.ctrl.afc_download(root.pendingDownloadPath, selectedFolder.toString());
                root.pendingDownloadPath = "";
            }
        }
    }

    FileDialog {
        id: uploadFileDialog
        title: "Seleccionar archivo para subir al iPhone"
        onAccepted: root.ctrl.afc_upload(selectedFile.toString())
    }

    // Header
    RowLayout {
        Layout.fillWidth: true
        spacing: root.uiTheme.space4

        ColumnLayout {
            Layout.fillWidth: true
            spacing: root.uiTheme.space1

            Text {
                text: "Archivos"
                color: root.uiTheme.text
                font.family: root.uiTheme.display
                font.pixelSize: root.uiTheme.page
                font.weight: Font.DemiBold
            }

            Text {
                Layout.fillWidth: true
                text: root.ctrl.afc_scope_label + " · " + root.ctrl.afc_status
                color: root.uiTheme.textMuted
                font.family: root.uiTheme.family
                font.pixelSize: root.uiTheme.body
                elide: Text.ElideRight
            }
        }

        RowLayout {
            Layout.alignment: Qt.AlignTop
            spacing: root.uiTheme.space2

            TextButton {
                theme: root.uiTheme
                enabled: root.ctrl.connected && !root.ctrl.afc_loading
                text: "Subir"
                onClicked: uploadFileDialog.open()
            }

            TextButton {
                theme: root.uiTheme
                enabled: root.ctrl.connected && !root.ctrl.afc_loading
                text: "Nueva carpeta"
                onClicked: root.showMkdirBar = !root.showMkdirBar
            }

            TextButton {
                theme: root.uiTheme
                primary: true
                enabled: root.ctrl.connected && !root.ctrl.afc_loading
                text: root.ctrl.afc_loading ? "Cargando" : "Explorar"
                onClicked: root.ctrl.afc_browse(root.ctrl.afc_path)
            }
        }
    }

    // Quick jumps (DCIM, Root, Downloads, HouseArrest apps)
    ColumnLayout {
        Layout.fillWidth: true
        spacing: root.uiTheme.space2

        Flow {
            Layout.fillWidth: true
            spacing: root.uiTheme.space2

            TextButton {
                theme: root.uiTheme
                enabled: root.ctrl.connected
                text: "Fotos (/DCIM)"
                onClicked: root.ctrl.afc_open_app_docs("", "Medios (AFC)")
            }

            TextButton {
                theme: root.uiTheme
                enabled: root.ctrl.connected
                text: "Raíz (/)"
                onClicked: {
                    root.ctrl.afc_open_app_docs("", "Medios (AFC)");
                    root.ctrl.afc_browse("/");
                }
            }

            TextButton {
                theme: root.uiTheme
                enabled: root.ctrl.connected
                text: "Descargas"
                onClicked: root.ctrl.afc_browse("/Downloads")
            }

            TextButton {
                theme: root.uiTheme
                enabled: root.ctrl.connected
                text: "Apps compartidas"
                onClicked: root.ctrl.afc_load_sharing_apps()
            }
        }

        // Apps with File Sharing (HouseArrest)
        Flow {
            visible: root.appItems.length > 0
            Layout.fillWidth: true
            spacing: root.uiTheme.space2

            Repeater {
                model: root.appItems

                TextButton {
                    required property var modelData
                    theme: root.uiTheme
                    text: modelData.name
                    onClicked: root.ctrl.afc_open_app_docs(modelData.bundle_id, modelData.name)
                }
            }
        }
    }

    // Inline mkdir bar
    Rectangle {
        visible: root.showMkdirBar
        Layout.fillWidth: true
        implicitHeight: 44
        radius: root.uiTheme.radiusControl
        color: root.uiTheme.sidebar
        border.color: root.uiTheme.line

        RowLayout {
            anchors.fill: parent
            anchors.leftMargin: root.uiTheme.space3
            anchors.rightMargin: root.uiTheme.space2
            spacing: root.uiTheme.space2

            TextInput {
                id: mkdirInput
                Layout.fillWidth: true
                color: root.uiTheme.text
                font.family: root.uiTheme.family
                font.pixelSize: root.uiTheme.body
                clip: true

                Text {
                    visible: mkdirInput.text === ""
                    text: "Nombre de la nueva carpeta..."
                    color: root.uiTheme.textFaint
                    font: mkdirInput.font
                }

                Keys.onReturnPressed: {
                    if (mkdirInput.text.trim() !== "") {
                        root.ctrl.afc_mkdir(mkdirInput.text.trim());
                        mkdirInput.text = "";
                        root.showMkdirBar = false;
                    }
                }
            }

            TextButton {
                theme: root.uiTheme
                primary: true
                text: "Crear"
                onClicked: {
                    if (mkdirInput.text.trim() !== "") {
                        root.ctrl.afc_mkdir(mkdirInput.text.trim());
                        mkdirInput.text = "";
                        root.showMkdirBar = false;
                    }
                }
            }
        }
    }

    // Inline photo preview when an image is opened
    Rectangle {
        visible: root.ctrl.preview_image_url !== ""
        Layout.fillWidth: true
        implicitHeight: 240
        radius: root.uiTheme.radiusMenu
        color: root.uiTheme.sidebar
        border.color: root.uiTheme.line
        clip: true

        Image {
            anchors.fill: parent
            anchors.margins: root.uiTheme.space3
            source: root.ctrl.preview_image_url
            fillMode: Image.PreserveAspectFit
            cache: false
            smooth: true
        }

        Rectangle {
            anchors.top: parent.top
            anchors.left: parent.left
            anchors.right: parent.right
            height: 36
            color: "#CC0e0e0f"

            RowLayout {
                anchors.fill: parent
                anchors.leftMargin: root.uiTheme.space3
                anchors.rightMargin: root.uiTheme.space2

                Text {
                    Layout.fillWidth: true
                    text: root.ctrl.preview_file_name
                    color: root.uiTheme.text
                    font.family: root.uiTheme.mono
                    font.pixelSize: root.uiTheme.small
                    elide: Text.ElideMiddle
                }

                TextButton {
                    theme: root.uiTheme
                    text: "Cerrar"
                    onClicked: root.ctrl.afc_close_preview()
                }
            }
        }
    }

    // Path bar & file list
    SectionGroup {
        theme: root.uiTheme
        title: root.ctrl.afc_path
        note: root.fileItems.length + " elementos"

        // Up directory row
        Item {
            visible: root.ctrl.afc_path !== "/" && !(root.ctrl.afc_scope_bundle !== "" && root.ctrl.afc_path === "/Documents")
            Layout.fillWidth: true
            implicitHeight: root.uiTheme.row

            Rectangle {
                anchors.fill: parent
                anchors.leftMargin: -root.uiTheme.space2
                anchors.rightMargin: -root.uiTheme.space2
                radius: root.uiTheme.radiusControl
                color: upMouse.containsMouse ? root.uiTheme.hover : "transparent"
            }

            Rectangle {
                width: parent.width
                height: 1
                color: root.uiTheme.line
            }

            RowLayout {
                anchors.fill: parent
                spacing: root.uiTheme.space2
                Text {
                    text: ".."
                    color: root.uiTheme.textMuted
                    font.family: root.uiTheme.mono
                    font.pixelSize: root.uiTheme.body
                }
                Text {
                    Layout.fillWidth: true
                    text: "Carpeta superior"
                    color: root.uiTheme.textFaint
                    font.family: root.uiTheme.family
                    font.pixelSize: root.uiTheme.small
                }
            }

            MouseArea {
                id: upMouse
                anchors.fill: parent
                hoverEnabled: true
                cursorShape: Qt.PointingHandCursor
                onClicked: root.ctrl.afc_go_up()
            }
        }

        // Empty list state
        Item {
            visible: root.fileItems.length === 0
            Layout.fillWidth: true
            implicitHeight: 96

            Rectangle {
                width: parent.width
                height: 1
                color: root.uiTheme.line
            }

            Text {
                anchors.centerIn: parent
                text: root.ctrl.connected
                      ? "Pulsa Explorar o selecciona Fotos (/DCIM) para listar archivos."
                      : "Conecta tu iPhone por USB para explorar sus archivos."
                color: root.uiTheme.textMuted
                font.family: root.uiTheme.family
                font.pixelSize: root.uiTheme.body
            }
        }

        // Ruled entries
        Repeater {
            model: root.fileItems

            Item {
                id: entryRow
                required property var modelData
                Layout.fillWidth: true
                implicitHeight: root.uiTheme.row

                Rectangle {
                    anchors.fill: parent
                    anchors.leftMargin: -root.uiTheme.space2
                    anchors.rightMargin: -root.uiTheme.space2
                    radius: root.uiTheme.radiusControl
                    color: entryMouse.containsMouse ? root.uiTheme.hover : "transparent"
                    Behavior on color { ColorAnimation { duration: root.uiTheme.fast } }
                }

                Rectangle {
                    width: parent.width
                    height: 1
                    color: root.uiTheme.line
                }

                MouseArea {
                    id: entryMouse
                    anchors.fill: parent
                    hoverEnabled: true
                    cursorShape: (entryRow.modelData.is_dir || entryRow.modelData.kind === "image") ? Qt.PointingHandCursor : Qt.ArrowCursor
                    onClicked: {
                        if (entryRow.modelData.is_dir) {
                            root.ctrl.afc_browse(entryRow.modelData.path);
                        } else if (entryRow.modelData.kind === "image") {
                            root.ctrl.afc_preview(entryRow.modelData.path);
                        }
                    }
                }

                RowLayout {
                    anchors.fill: parent
                    spacing: root.uiTheme.space3

                    Image {
                        source: entryRow.modelData.is_dir
                                ? "qrc:/icons/file.svg"
                                : (entryRow.modelData.kind === "image" ? "qrc:/icons/display.svg" : "qrc:/icons/file.svg")
                        sourceSize.width: 15
                        sourceSize.height: 15
                        width: 15
                        height: 15
                        opacity: entryRow.modelData.is_dir ? 0.9 : 0.55
                    }

                    Text {
                        Layout.fillWidth: true
                        text: entryRow.modelData.name
                        color: root.uiTheme.text
                        font.family: root.uiTheme.family
                        font.pixelSize: root.uiTheme.body
                        font.weight: entryRow.modelData.is_dir ? Font.DemiBold : Font.Normal
                        elide: Text.ElideMiddle
                    }

                    Text {
                        text: entryRow.modelData.size_text
                        color: root.uiTheme.textMuted
                        font.family: root.uiTheme.family
                        font.pixelSize: root.uiTheme.small
                        font.features: root.uiTheme.tabular
                    }

                    RowLayout {
                        spacing: root.uiTheme.space1
                        visible: !entryRow.modelData.is_dir

                        TextButton {
                            theme: root.uiTheme
                            text: "Guardar"
                            onClicked: {
                                root.pendingDownloadPath = entryRow.modelData.path;
                                downloadDirDialog.open();
                            }
                        }

                        TextButton {
                            theme: root.uiTheme
                            destructive: true
                            text: "Borrar"
                            onClicked: root.ctrl.afc_delete(entryRow.modelData.path)
                        }
                    }
                }
            }
        }
    }
}
