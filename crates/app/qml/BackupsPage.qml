import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

ColumnLayout {
    id: root

    required property var uiTheme
    required property var ctrl
    signal copyRequested(string text)

    property var backupItems: {
        try {
            return JSON.parse(root.ctrl.backups_json || "[]");
        } catch (e) {
            return [];
        }
    }

    Layout.fillWidth: true
    spacing: uiTheme.space6

    // Header
    RowLayout {
        Layout.fillWidth: true
        spacing: root.uiTheme.space4

        ColumnLayout {
            Layout.fillWidth: true
            spacing: root.uiTheme.space1

            Text {
                text: "Copias de seguridad"
                color: root.uiTheme.text
                font.family: root.uiTheme.display
                font.pixelSize: root.uiTheme.page
                font.weight: Font.DemiBold
            }

            Text {
                Layout.fillWidth: true
                text: root.ctrl.backup_status
                color: root.uiTheme.textMuted
                font.family: root.uiTheme.family
                font.pixelSize: root.uiTheme.body
                wrapMode: Text.Wrap
            }
        }

        RowLayout {
            Layout.alignment: Qt.AlignTop
            spacing: root.uiTheme.space2

            TextButton {
                theme: root.uiTheme
                text: "Abrir carpeta"
                onClicked: root.ctrl.open_local_path(root.ctrl.backup_root_dir)
            }

            TextButton {
                theme: root.uiTheme
                primary: true
                enabled: root.ctrl.connected && root.ctrl.paired && !root.ctrl.backup_busy
                text: root.ctrl.backup_busy ? "Copiando..." : "Nueva copia"
                onClicked: root.ctrl.start_backup()
            }
        }
    }

    // Live backup progress section
    SectionGroup {
        theme: root.uiTheme
        visible: root.ctrl.backup_busy || root.ctrl.backup_progress > 0
        title: "Progreso actual"
        note: root.ctrl.backup_progress.toFixed(1) + "%"

        RuledRow {
            theme: root.uiTheme
            label: "Transferencia mobilebackup2"
            showMeter: true
            meterPercent: root.ctrl.backup_progress
            meterColor: root.ctrl.backup_progress >= 100 ? root.uiTheme.positive : root.uiTheme.text
            value: root.ctrl.backup_bytes_text
            valueColor: root.uiTheme.text
        }

        RuledRow {
            theme: root.uiTheme
            label: "Archivos recibidos"
            value: String(root.ctrl.backup_files_count)
        }
    }

    // Storage destination
    SectionGroup {
        theme: root.uiTheme
        title: "Destino local"

        RuledRow {
            theme: root.uiTheme
            label: "Carpeta de copias"
            value: root.ctrl.backup_root_dir
            monospace: true
            copyable: true
            onCopyRequested: function(t) { root.copyRequested(t); }
        }
    }

    // Existing backups list
    SectionGroup {
        theme: root.uiTheme
        title: "Copias guardadas"
        note: root.backupItems.length > 0 ? (root.backupItems.length + " disponibles") : "Vacío"

        Item {
            visible: root.backupItems.length === 0
            Layout.fillWidth: true
            implicitHeight: 96

            Rectangle {
                width: parent.width
                height: 1
                color: root.uiTheme.line
            }

            Text {
                anchors.centerIn: parent
                text: "Todavía no hay copias locales en ~/Backups/iPhoneMaster."
                color: root.uiTheme.textMuted
                font.family: root.uiTheme.family
                font.pixelSize: root.uiTheme.body
            }
        }

        Repeater {
            model: root.backupItems

            Item {
                id: bkRow
                required property var modelData
                Layout.fillWidth: true
                implicitHeight: 60

                Rectangle {
                    width: parent.width
                    height: 1
                    color: root.uiTheme.line
                }

                RowLayout {
                    anchors.fill: parent
                    spacing: root.uiTheme.space3

                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 2

                        Text {
                            Layout.fillWidth: true
                            text: bkRow.modelData.device_name + " · " + bkRow.modelData.model_name
                            color: root.uiTheme.text
                            font.family: root.uiTheme.family
                            font.pixelSize: root.uiTheme.body
                            font.weight: Font.DemiBold
                            elide: Text.ElideRight
                        }

                        Text {
                            Layout.fillWidth: true
                            text: "iOS " + bkRow.modelData.ios_version
                                  + " · " + bkRow.modelData.last_backup_date
                                  + (bkRow.modelData.is_encrypted ? " · Cifrada" : " · Sin cifrar")
                                  + (bkRow.modelData.has_manifest_db ? " · Manifest.db" : "")
                            color: root.uiTheme.textMuted
                            font.family: root.uiTheme.family
                            font.pixelSize: root.uiTheme.small
                            elide: Text.ElideRight
                        }
                    }

                    Text {
                        text: bkRow.modelData.size_text
                        color: root.uiTheme.text
                        font.family: root.uiTheme.family
                        font.pixelSize: root.uiTheme.body
                        font.features: root.uiTheme.tabular
                    }

                    TextButton {
                        theme: root.uiTheme
                        text: "Abrir"
                        onClicked: root.ctrl.open_local_path(bkRow.modelData.path)
                    }
                }
            }
        }
    }
}
