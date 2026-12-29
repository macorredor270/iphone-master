import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

// Everything the phone reports about itself, searchable.
SectionGroup {
    id: root

    required property var ctrl
    signal copyRequested(string text)

    readonly property var sections: {
        try { return JSON.parse(ctrl.report_json || "[]"); }
        catch (e) { return []; }
    }
    readonly property var allRows: {
        var out = [];
        for (var i = 0; i < sections.length; i++) {
            var rows = sections[i].rows;
            for (var j = 0; j < rows.length; j++) {
                out.push({
                    section: sections[i].title,
                    name: rows[j][0],
                    value: rows[j][1],
                    haystack: (sections[i].title + " " + rows[j][0] + " " + rows[j][1]).toLowerCase()
                });
            }
        }
        return out;
    }
    property string query: ""
    readonly property var shownRows: {
        var words = query.toLowerCase().split(" ").filter(function(w) { return w !== ""; });
        if (words.length === 0)
            return allRows;
        return allRows.filter(function(row) {
            return words.every(function(w) { return row.haystack.indexOf(w) >= 0; });
        });
    }

    title: "Todos los datos"
    note: ctrl.report_busy ? "Leyendo el iPhone..."
                           : (shownRows.length + (query !== "" ? " de " + allRows.length : "") + " datos")

    RowLayout {
        Layout.fillWidth: true
        Layout.bottomMargin: root.theme.space3
        spacing: root.theme.space2

        Field {
            theme: root.theme
            Layout.fillWidth: true
            placeholderText: "Buscar: IMEI, cámara, temperatura, módem..."
            onTextChanged: searchDelay.restart()

            Timer {
                id: searchDelay
                interval: 150
                onTriggered: root.query = parent.text
            }
        }
        TextButton {
            theme: root.theme
            text: "Volver a leer"
            enabled: !root.ctrl.report_busy
            onClicked: root.ctrl.load_report()
        }
        TextButton {
            theme: root.theme
            text: "Guardar JSON"
            enabled: root.allRows.length > 0
            onClicked: root.ctrl.export_report()
        }
    }

    Rectangle {
        Layout.fillWidth: true
        implicitHeight: 460
        radius: root.theme.radiusControl
        color: root.theme.sidebar
        border.color: root.theme.line

        ListView {
            id: list
            anchors.fill: parent
            anchors.margins: 1
            clip: true
            model: root.shownRows
            boundsBehavior: Flickable.StopAtBounds
            ScrollBar.vertical: ScrollBar {}

            delegate: Item {
                id: row
                required property int index
                required property var modelData
                readonly property bool first: index === 0
                                              || root.shownRows[index - 1]?.section !== modelData.section
                property bool copied: false
                width: list.width
                height: (first ? 34 : 0) + 30

                Text {
                    visible: row.first
                    x: root.theme.space3
                    y: 12
                    text: row.modelData.section
                    color: root.theme.text
                    font.family: root.theme.family
                    font.pixelSize: root.theme.small
                    font.weight: Font.DemiBold
                }

                Rectangle {
                    anchors.bottom: parent.bottom
                    width: parent.width
                    height: 30
                    color: rowMouse.containsMouse ? root.theme.hover : "transparent"

                    RowLayout {
                        anchors.fill: parent
                        anchors.leftMargin: root.theme.space3
                        anchors.rightMargin: root.theme.space4
                        spacing: root.theme.space3

                        Text {
                            Layout.fillWidth: true
                            Layout.preferredWidth: 1
                            text: row.modelData.name
                            color: root.theme.textMuted
                            font.family: root.theme.family
                            font.pixelSize: root.theme.small
                            elide: Text.ElideMiddle
                        }
                        Text {
                            Layout.fillWidth: true
                            Layout.preferredWidth: 1
                            horizontalAlignment: Text.AlignRight
                            text: row.copied ? "Copiado" : row.modelData.value
                            textFormat: Text.PlainText
                            color: row.copied ? root.theme.positive : root.theme.text
                            font.family: root.theme.mono
                            font.pixelSize: 11
                            elide: Text.ElideRight
                            maximumLineCount: 1
                        }
                    }

                    MouseArea {
                        id: rowMouse
                        anchors.fill: parent
                        hoverEnabled: true
                        cursorShape: Qt.PointingHandCursor
                        onClicked: {
                            root.copyRequested(row.modelData.value);
                            row.copied = true;
                            copiedDelay.restart();
                        }
                    }
                }

                Timer {
                    id: copiedDelay
                    interval: 1200
                    onTriggered: row.copied = false
                }
            }
        }

        Text {
            anchors.centerIn: parent
            visible: root.shownRows.length === 0
            text: root.ctrl.report_busy ? "Leyendo todos los datos del iPhone..."
                                        : (root.query !== "" ? "Nada coincide con la búsqueda" : "Sin datos. Pulsa Volver a leer.")
            color: root.theme.textMuted
            font.family: root.theme.family
            font.pixelSize: root.theme.body
        }
    }
}
