import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

// A list that fills what is left of the window and keeps its place when its rows change.
ListView {
    id: root

    // For JavaScript arrays; without it, `model` is used as it is.
    property var rows
    property real room: 420

    Layout.fillWidth: true
    implicitHeight: Math.min(contentHeight, Math.max(260, room))
    clip: true
    reuseItems: true
    boundsBehavior: Flickable.StopAtBounds
    onRowsChanged: {
        var place = contentY;
        model = rows;
        contentY = Math.max(0, Math.min(place, contentHeight - height));
    }

    ScrollBar.vertical: ScrollBar { policy: ScrollBar.AsNeeded }
}
