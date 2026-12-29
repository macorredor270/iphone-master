import QtQuick
import QtQuick.Layouts

// A received file (absolute path) or link, with its thumbnail and an open button.
Item {
    id: root

    required property var theme
    required property string item

    readonly property bool isFile: item.startsWith("/")
    readonly property url target: isFile
                                  ? "file://" + item.split("/").map(encodeURIComponent).join("/")
                                  : item

    Layout.fillWidth: true
    implicitHeight: 54

    Rectangle { width: parent.width; height: 1; color: root.theme.line }

    RowLayout {
        anchors.fill: parent
        spacing: root.theme.space3

        Item {
            Layout.preferredWidth: 38
            Layout.preferredHeight: 38

            Image {
                id: thumbnail
                anchors.fill: parent
                source: root.isFile && /\.(jpe?g|png|gif)$/i.test(root.item) ? root.target : ""
                sourceSize.width: 114
                sourceSize.height: 114
                fillMode: Image.PreserveAspectCrop
                autoTransform: true
                asynchronous: true
                clip: true
            }

            Image {
                anchors.centerIn: parent
                visible: thumbnail.status !== Image.Ready
                source: root.isFile ? "qrc:/icons/file.svg" : "qrc:/icons/wifi.svg"
                sourceSize.width: 18
                sourceSize.height: 18
                opacity: 0.68
            }
        }

        Text {
            Layout.fillWidth: true
            text: root.isFile ? root.item.split("/").pop() : root.item
            textFormat: Text.PlainText
            color: root.theme.text
            font.family: root.theme.family
            font.pixelSize: root.theme.body
            elide: Text.ElideMiddle
        }

        TextButton {
            // The sender chooses the link, so only web addresses can be opened.
            visible: root.isFile || /^https?:\/\//i.test(root.item)
            theme: root.theme
            text: "Abrir"
            onClicked: Qt.openUrlExternally(root.target)
        }
    }
}
