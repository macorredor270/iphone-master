import QtQuick
import QtQuick.Layouts

// A destructive button that asks once more before it acts.
RowLayout {
    id: root

    required property var theme
    required property string text
    property string question: "Confirmar"
    property bool asking: false

    signal confirmed

    spacing: theme.space2

    TextButton {
        theme: root.theme
        visible: root.asking
        text: "Cancelar"
        onClicked: root.asking = false
    }
    TextButton {
        theme: root.theme
        destructive: true
        text: root.asking ? root.question : root.text
        onClicked: {
            if (root.asking)
                root.confirmed();
            root.asking = !root.asking;
        }
    }
}
