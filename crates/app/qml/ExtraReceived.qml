import QtQuick
import QtQuick.Layouts
import Qt.labs.folderlistmodel

ColumnLayout {
    id: root

    required property var uiTheme
    required property var ctrl
    property real room: 420

    spacing: uiTheme.space4

    FolderListModel {
        id: files
        folder: "file://" + root.ctrl.airdrop_download_dir.split("/").map(encodeURIComponent).join("/")
        showDirs: false
        sortField: FolderListModel.Time
    }

    RowLayout {
        Layout.fillWidth: true

        LabNote {
            theme: root.uiTheme
            idle: files.count === 0 ? "Todavía no has recibido nada." : files.count === 1 ? "1 archivo" : files.count + " archivos, lo más nuevo primero"
        }
        TextButton {
            theme: root.uiTheme
            text: "Abrir carpeta"
            onClicked: root.ctrl.open_local_path(root.ctrl.airdrop_download_dir)
        }
    }

    LabList {
        room: root.room
        model: files
        delegate: ReceivedRow {
            required property string filePath
            width: ListView.view.width
            theme: root.uiTheme
            item: filePath
        }
    }
}
