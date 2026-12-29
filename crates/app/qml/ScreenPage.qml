import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

ColumnLayout {
    id: root

    required property var uiTheme
    required property var ctrl
    signal copyRequested(string text)

    property int rotationAngle: 0
    property int availableHeight: 700
    // Where the picture goes in full screen
    property Item fullScreenHost: null
    property bool fullScreenWanted: false
    readonly property bool fullScreen: fullScreenWanted && ctrl.screen_active

    Shortcut {
        sequence: "F11"
        enabled: root.visible && root.ctrl.screen_active
        onActivated: root.fullScreenWanted = !root.fullScreenWanted
    }
    Shortcut {
        sequence: "Escape"
        enabled: root.fullScreen
        onActivated: root.fullScreenWanted = false
    }
    Connections {
        target: viewer
        function onLiveChanged() {
            if (!viewer.live)
                root.fullScreenWanted = false;
        }
    }

    Layout.fillWidth: true
    spacing: uiTheme.space6

    // Header
    RowLayout {
        Layout.fillWidth: true
        spacing: uiTheme.space4

        ColumnLayout {
            Layout.fillWidth: true
            spacing: uiTheme.space1

            Text {
                text: "Pantalla"
                color: root.uiTheme.text
                font.family: root.uiTheme.display
                font.pixelSize: root.uiTheme.page
                font.weight: Font.DemiBold
            }

            Text {
                Layout.fillWidth: true
                text: root.ctrl.screen_status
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
                primary: !root.ctrl.screen_active
                destructive: root.ctrl.screen_active
                enabled: root.ctrl.connected && !root.ctrl.screen_busy
                text: root.ctrl.screen_busy
                      ? "Conectando"
                      : (root.ctrl.screen_active ? "Detener" : "Iniciar")
                onClicked: {
                    if (root.ctrl.screen_active)
                        root.ctrl.stop_screen_mirror();
                    else
                        root.ctrl.start_screen_mirror(viewer.video);
                }
            }

            TextButton {
                theme: root.uiTheme
                enabled: root.ctrl.connected
                text: "Capturar"
                onClicked: root.ctrl.take_screenshot()
            }

            TextButton {
                theme: root.uiTheme
                visible: root.ctrl.screen_active
                destructive: root.ctrl.screen_recording
                text: root.ctrl.screen_recording ? "Parar MP4" : "Grabar MP4"
                onClicked: root.ctrl.toggle_screen_recording()
            }

            TextButton {
                theme: root.uiTheme
                text: "Rotar"
                onClicked: root.rotationAngle = (root.rotationAngle + 90) % 360
            }

            TextButton {
                theme: root.uiTheme
                visible: root.ctrl.screen_active
                text: "Pantalla completa"
                onClicked: root.fullScreenWanted = true
            }
        }
    }

    // Live Viewport
    Rectangle {
        id: viewport
        Layout.fillWidth: true
        implicitHeight: Math.max(420, root.availableHeight - 160)
        radius: root.uiTheme.radiusMenu
        color: root.uiTheme.sidebar
        border.color: root.ctrl.screen_recording ? root.uiTheme.critical : root.uiTheme.line
        border.width: 1
        clip: true

        Behavior on border.color {
            ColorAnimation { duration: root.uiTheme.fast }
        }

        // Empty viewport state
        ColumnLayout {
            visible: root.ctrl.screen_frame_url === "" && !root.ctrl.screen_active
            anchors.centerIn: parent
            spacing: root.uiTheme.space3

            Image {
                Layout.alignment: Qt.AlignHCenter
                source: "qrc:/icons/display.svg"
                sourceSize.width: 28
                sourceSize.height: 28
                width: 28
                height: 28
                opacity: 0.3
            }

            Text {
                Layout.alignment: Qt.AlignHCenter
                text: root.ctrl.connected ? "Visor preparado" : "Conecta tu iPhone por USB"
                color: root.uiTheme.text
                font.family: root.uiTheme.family
                font.pixelSize: root.uiTheme.title
                font.weight: Font.DemiBold
            }

            Text {
                Layout.alignment: Qt.AlignHCenter
                horizontalAlignment: Text.AlignHCenter
                text: "Vídeo en directo por cable USB, sin jailbreak.\nPulsa Iniciar para ver la pantalla o Capturar para guardar un PNG."
                color: root.uiTheme.textMuted
                font.family: root.uiTheme.family
                font.pixelSize: root.uiTheme.small
                lineHeight: 1.4
            }
        }

        PhoneViewer {
            id: viewer
            parent: root.fullScreen ? root.fullScreenHost : viewport
            anchors.fill: parent
            anchors.margins: root.fullScreen ? 0 : root.uiTheme.space2
            ctrl: root.ctrl
            rotationAngle: root.rotationAngle
        }

        // Last saved screenshot
        Image {
            id: stillFrame
            visible: root.ctrl.screen_frame_url !== "" && !root.ctrl.screen_active
            anchors.centerIn: parent
            width: (root.rotationAngle % 180 === 0) ? (parent.width - 32) : (parent.height - 32)
            height: (root.rotationAngle % 180 === 0) ? (parent.height - 32) : (parent.width - 32)
            source: root.ctrl.screen_frame_url
            fillMode: Image.PreserveAspectFit
            cache: false
            smooth: true
            asynchronous: false
            rotation: root.rotationAngle

            Behavior on rotation {
                NumberAnimation {
                    duration: root.uiTheme.normal
                    easing.type: root.uiTheme.easing
                }
            }
        }

        // Quiet recording indicator inside viewport corner
        Rectangle {
            visible: root.ctrl.screen_recording
            anchors.top: parent.top
            anchors.right: parent.right
            anchors.margins: root.uiTheme.space3
            radius: root.uiTheme.radiusControl
            color: "#CC141415"
            border.color: root.uiTheme.line
            implicitWidth: recRow.implicitWidth + 16
            implicitHeight: 24

            RowLayout {
                id: recRow
                anchors.centerIn: parent
                spacing: 6

                Rectangle {
                    width: 6
                    height: 6
                    radius: 3
                    color: root.uiTheme.critical
                }

                Text {
                    text: "REC MP4"
                    color: root.uiTheme.text
                    font.family: root.uiTheme.mono
                    font.pixelSize: 11
                }
            }
        }
    }

    RowLayout {
        visible: root.ctrl.screen_active
        Layout.fillWidth: true
        spacing: root.uiTheme.space2

        Repeater {
            model: [
                { label: "Inicio", name: "home" },
                { label: "Multitarea", name: "switcher" },
                { label: "Bloquear", name: "lock" },
                { label: "Vol −", name: "volume_down" },
                { label: "Vol +", name: "volume_up" }
            ]

            TextButton {
                required property var modelData
                theme: root.uiTheme
                text: modelData.label
                onClicked: {
                    if (modelData.name === "switcher") {
                        root.ctrl.screen_button("home");
                        secondPress.restart();
                    } else {
                        root.ctrl.screen_button(modelData.name);
                    }
                    viewer.forceActiveFocus();
                }
            }
        }

        // Two presses of Home open the app switcher
        Timer {
            id: secondPress
            interval: 120
            onTriggered: root.ctrl.screen_button("home")
        }

        Text {
            Layout.fillWidth: true
            horizontalAlignment: Text.AlignRight
            text: "Ratón y rueda = dedo · clic derecho = Inicio · teclado directo · F11"
            color: root.uiTheme.textFaint
            font.family: root.uiTheme.family
            font.pixelSize: root.uiTheme.small
            elide: Text.ElideRight
        }
    }

    // Telemetry & last saved output
    SectionGroup {
        theme: root.uiTheme
        title: "Sesión de captura"
        note: root.ctrl.screen_active ? (root.ctrl.screen_fps + " fps") : "Inactivo"

        RuledRow {
            theme: root.uiTheme
            label: "Motor de transporte"
            value: root.ctrl.screen_engine
            monospace: true
        }

        RuledRow {
            theme: root.uiTheme
            label: "Último archivo guardado"
            value: root.ctrl.screen_last_output !== "" ? root.ctrl.screen_last_output : "—"
            monospace: true
            copyable: root.ctrl.screen_last_output !== ""
            onCopyRequested: function(t) { root.copyRequested(t); }
        }

        Item {
            visible: root.ctrl.screen_last_output !== ""
            Layout.fillWidth: true
            implicitHeight: root.uiTheme.row

            Rectangle {
                width: parent.width
                height: 1
                color: root.uiTheme.line
            }

            RowLayout {
                anchors.fill: parent
                Text {
                    Layout.fillWidth: true
                    text: "Carpeta de capturas y vídeos"
                    color: root.uiTheme.textMuted
                    font.family: root.uiTheme.family
                    font.pixelSize: root.uiTheme.small
                }
                TextButton {
                    theme: root.uiTheme
                    text: "Abrir carpeta"
                    onClicked: root.ctrl.open_local_path(root.ctrl.screen_last_output)
                }
            }
        }
    }
}
