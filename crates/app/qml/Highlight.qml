import QtQuick

// Rubber-band sliding selection indicator (MacDots style)
Rectangle {
    id: root

    required property var theme
    required property real place
    required property real extent
    required property real across
    property real shift: 0
    property bool settled: false

    property real quick: place
    property real slow: place
    property real reach: extent
    readonly property real start: Math.min(quick, slow)
    readonly property real span: reach + Math.abs(quick - slow)

    color: theme.control
    radius: theme.radiusControl
    x: shift
    y: start
    width: across
    height: span

    Component.onCompleted: Qt.callLater(function() { settled = true; })

    Behavior on quick {
        enabled: root.settled
        NumberAnimation {
            duration: Math.round(root.theme.glide * 0.6)
            easing.type: root.theme.easing
        }
    }

    Behavior on slow {
        enabled: root.settled
        NumberAnimation {
            duration: root.theme.glide
            easing.type: root.theme.easing
        }
    }

    Behavior on reach {
        enabled: root.settled
        NumberAnimation {
            duration: root.theme.glide
            easing.type: root.theme.easing
        }
    }
}
