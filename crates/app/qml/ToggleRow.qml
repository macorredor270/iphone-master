import QtQuick

ItemRow {
    id: root

    property bool on: false

    signal toggled(bool on)

    clickable: true
    onClicked: toggled(!on)
    Accessible.role: Accessible.CheckBox
    Accessible.name: label
    Accessible.checked: on

    Rectangle {
        implicitWidth: 34
        implicitHeight: 20
        radius: 10
        color: root.on ? root.theme.positive : root.theme.track
        Behavior on color { ColorAnimation { duration: root.theme.fast } }

        Rectangle {
            x: root.on ? 16 : 2
            y: 2
            width: 16
            height: 16
            radius: 8
            color: "white"
            Behavior on x { NumberAnimation { duration: root.theme.normal; easing.type: root.theme.easing } }
        }
    }
}
