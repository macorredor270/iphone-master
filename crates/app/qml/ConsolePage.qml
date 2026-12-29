import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

ColumnLayout {
    id: root

    required property var uiTheme
    required property var ctrl
    property int availableHeight: 700

    // Reading old lines pauses the list; the file keeps recording.
    property bool follow: true
    property string shownJson: "[]"
    readonly property string incoming: ctrl.syslog_json
    readonly property var lines: JSON.parse(shownJson)

    onIncomingChanged: if (follow && visible) shownJson = incoming
    onFollowChanged: if (follow) shownJson = incoming
    onVisibleChanged: if (visible && ctrl.connected && ctrl.paired) ctrl.start_syslog()

    Layout.fillWidth: true
    spacing: uiTheme.space4

    RowLayout {
        Layout.fillWidth: true
        spacing: root.uiTheme.space2

        ColumnLayout {
            Layout.fillWidth: true
            spacing: root.uiTheme.space1

            Text {
                text: "Consola"
                color: root.uiTheme.text
                font.family: root.uiTheme.display
                font.pixelSize: root.uiTheme.page
                font.weight: Font.DemiBold
            }
            Text {
                Layout.fillWidth: true
                text: root.ctrl.syslog_running
                      ? "Grabando en " + root.ctrl.syslog_path
                      : (root.ctrl.syslog_path !== "" ? "Guardado en " + root.ctrl.syslog_path : "Logs internos de iOS en directo.")
                color: root.uiTheme.textMuted
                font.family: root.uiTheme.family
                font.pixelSize: root.uiTheme.small
                elide: Text.ElideMiddle
            }
        }

        TextButton {
            theme: root.uiTheme
            Layout.alignment: Qt.AlignTop
            primary: !root.ctrl.syslog_running
            destructive: root.ctrl.syslog_running
            enabled: root.ctrl.syslog_running || (root.ctrl.connected && root.ctrl.paired)
            text: root.ctrl.syslog_running ? "Detener" : "Iniciar"
            onClicked: root.ctrl.syslog_running ? root.ctrl.stop_syslog() : root.ctrl.start_syslog()
        }
        TextButton {
            theme: root.uiTheme
            Layout.alignment: Qt.AlignTop
            enabled: root.ctrl.syslog_path !== ""
            text: "Abrir carpeta"
            onClicked: root.ctrl.open_local_path(root.ctrl.syslog_path)
        }
    }

    RowLayout {
        Layout.fillWidth: true
        spacing: root.uiTheme.space2

        Field {
            theme: root.uiTheme
            Layout.fillWidth: true
            placeholderText: "Filtrar: SpringBoard, bluetoothd, ERROR..."
            onTextChanged: root.ctrl.filter_syslog(text)
        }
        TextButton {
            theme: root.uiTheme
            text: root.follow ? "Pausar" : "Seguir"
            primary: !root.follow
            onClicked: root.follow = !root.follow
        }
    }

    Rectangle {
        Layout.fillWidth: true
        implicitHeight: Math.max(260, root.availableHeight - 340)
        radius: root.uiTheme.radiusControl
        color: root.uiTheme.sidebar
        border.color: root.uiTheme.line

        ListView {
            id: list
            anchors.fill: parent
            anchors.margins: root.uiTheme.space2
            clip: true
            boundsBehavior: Flickable.StopAtBounds
            model: root.lines
            onModelChanged: if (root.follow) positionViewAtEnd()
            onMovementStarted: root.follow = false
            ScrollBar.vertical: ScrollBar {}

            delegate: Text {
                required property string modelData
                width: list.width - 10
                text: modelData
                textFormat: Text.PlainText
                wrapMode: Text.Wrap
                maximumLineCount: 6
                elide: Text.ElideRight
                color: modelData.indexOf(" ERROR ") === 12 || modelData.indexOf(" FALLO ") === 12
                       ? root.uiTheme.critical : root.uiTheme.textMuted
                font.family: root.uiTheme.mono
                font.pixelSize: 11
            }
        }
    }

    SectionGroup {
        theme: root.uiTheme
        title: "Actividad de la app"

        Rectangle {
            Layout.fillWidth: true
            implicitHeight: 130
            radius: root.uiTheme.radiusControl
            color: root.uiTheme.sidebar
            border.color: root.uiTheme.line

            ScrollView {
                anchors.fill: parent
                anchors.margins: root.uiTheme.space3

                TextArea {
                    readOnly: true
                    selectByMouse: true
                    text: root.ctrl.activity_log
                    textFormat: TextEdit.PlainText
                    color: root.uiTheme.textMuted
                    font.family: root.uiTheme.mono
                    font.pixelSize: 11
                    wrapMode: TextEdit.Wrap
                    background: null
                }
            }
        }
    }
}
