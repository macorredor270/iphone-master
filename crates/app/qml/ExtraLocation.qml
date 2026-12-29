import QtQuick
import QtQuick.Layouts

ColumnLayout {
    id: root

    required property var uiTheme
    required property var ctrl
    property real room: 420
    readonly property bool working: gps.running
    property var place: null

    function choose(lat, lon) {
        place = { latitude: lat, longitude: lon, accuracy: 0 };
        coordinates.text = lat.toFixed(6) + ", " + lon.toFixed(6);
        gps.send({ lat: lat, lon: lon });
    }
    function read() {
        var numbers = coordinates.text.split(/[,;\s]+/).filter(n => n !== "").map(Number);
        var valid = numbers.length === 2 && Math.abs(numbers[0]) <= 90 && Math.abs(numbers[1]) <= 180;
        return valid ? numbers : null;
    }

    spacing: uiTheme.space4

    property LabOp gps: LabOp { ctrl: root.ctrl; op: "gps" }

    MapView {
        Layout.fillWidth: true
        implicitHeight: Math.max(260, root.room - 90)
        uiTheme: root.uiTheme
        ctrl: root.ctrl
        follow: false
        devices: root.place ? [{ id: "gps", name: root.gps.running ? "El iPhone cree estar aquí" : "Punto elegido",
                                 online: root.gps.running, location: root.place }] : []
        onTapped: function(lat, lon) { root.choose(lat, lon); }
    }

    RowLayout {
        Layout.fillWidth: true
        spacing: root.uiTheme.space2

        Field {
            id: coordinates
            theme: root.uiTheme
            Layout.fillWidth: true
            placeholderText: "Pulsa en el mapa o escribe latitud, longitud"
            onAccepted: {
                var numbers = root.read();
                if (numbers)
                    root.choose(numbers[0], numbers[1]);
            }
        }
        TextButton {
            theme: root.uiTheme
            primary: !root.gps.running
            destructive: root.gps.running
            enabled: !root.gps.stopping && (root.gps.running || root.read() !== null && coordinates.text !== "")
            text: root.gps.running ? "Volver a la real" : "Simular"
            onClicked: {
                if (root.gps.running) {
                    root.gps.stop();
                    return;
                }
                var numbers = root.read();
                root.choose(numbers[0], numbers[1]);
                root.gps.start({ lat: numbers[0], lon: numbers[1] });
            }
        }
    }
    LabNote {
        theme: root.uiTheme
        op: root.gps
        idle: root.gps.running ? "Afecta a todas las apps, también a Buscar. Pulsa en otro punto para moverte."
                               : "Afecta a todas las apps, también a Buscar, mientras esté activa y el cable conectado."
    }
}
