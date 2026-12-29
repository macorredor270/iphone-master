import QtQuick
import org.freedesktop.gstreamer.Qt6GLVideoItem 1.0

// The phone's screen, live. Mouse, wheel and keyboard go straight to the phone.
Item {
    id: root

    required property var ctrl
    property int rotationAngle: 0
    property alias video: liveVideo

    readonly property bool live: ctrl.screen_active
    readonly property int nativeWidth: ctrl.screen_width > 0 ? ctrl.screen_width : 1206
    readonly property int nativeHeight: ctrl.screen_height > 0 ? ctrl.screen_height : 2622
    // The encoder pads the picture on the right and at the bottom.
    readonly property int videoWidth: ctrl.video_width > 0 ? ctrl.video_width : nativeWidth
    readonly property int videoHeight: ctrl.video_height > 0 ? ctrl.video_height : nativeHeight
    readonly property bool sideways: rotationAngle % 180 !== 0
    readonly property real fit: Math.min((sideways ? height : width) / nativeWidth,
                                         (sideways ? width : height) / nativeHeight)
    readonly property bool windowActive: Window.active

    property var heldKeys: ({})

    function releaseKeys() {
        for (var code in heldKeys)
            ctrl.screen_key(Number(code), false);
        heldKeys = {};
    }

    onActiveFocusChanged: if (!activeFocus) releaseKeys()
    onWindowActiveChanged: if (!windowActive) releaseKeys()
    onLiveChanged: if (live) forceActiveFocus(); else heldKeys = {}

    Keys.enabled: live
    Keys.onPressed: function(event) {
        event.accepted = true;
        // The phone repeats held keys by itself.
        if (event.isAutoRepeat || event.nativeScanCode === 0)
            return;
        heldKeys[event.nativeScanCode] = true;
        ctrl.screen_key(event.nativeScanCode, true);
    }
    Keys.onReleased: function(event) {
        event.accepted = true;
        if (event.isAutoRepeat || !heldKeys[event.nativeScanCode])
            return;
        delete heldKeys[event.nativeScanCode];
        ctrl.screen_key(event.nativeScanCode, false);
    }

    Item {
        id: screen
        visible: root.live
        anchors.centerIn: parent
        width: Math.round(root.nativeWidth * root.fit)
        height: Math.round(root.nativeHeight * root.fit)
        rotation: root.rotationAngle
        clip: true

        // Drawn at the phone's own resolution, then reduced with mipmaps: no jagged text.
        layer.enabled: true
        layer.smooth: true
        layer.mipmap: true
        layer.textureSize: Qt.size(root.nativeWidth, root.nativeHeight)

        GstGLQt6VideoItem {
            id: liveVideo
            width: screen.width * root.videoWidth / root.nativeWidth
            height: screen.height * root.videoHeight / root.nativeHeight
        }

        MouseArea {
            id: touch
            anchors.fill: parent
            enabled: root.live
            acceptedButtons: Qt.LeftButton | Qt.RightButton
            preventStealing: true

            property bool dragging: false
            // Finger drawn by the wheel, from 0 to 1 on each axis
            property bool wheeling: false
            property real wheelX: 0
            property real wheelY: 0

            function send(down, mouse) {
                root.ctrl.screen_touch(down, mouse.x / width, mouse.y / height);
            }

            function endWheel() {
                if (!wheeling)
                    return;
                wheeling = false;
                wheelIdle.stop();
                root.ctrl.screen_touch(false, wheelX, wheelY);
            }

            function startWheel(x, y) {
                wheeling = true;
                // Away from the edges, where iOS starts its own gestures
                wheelX = Math.max(0.12, Math.min(0.88, x));
                wheelY = Math.max(0.15, Math.min(0.85, y));
                root.ctrl.screen_touch(true, wheelX, wheelY);
            }

            onPressed: function(mouse) {
                root.forceActiveFocus();
                endWheel();
                if (mouse.button === Qt.RightButton) {
                    root.ctrl.screen_button("home");
                    return;
                }
                dragging = true;
                send(true, mouse);
            }
            onPositionChanged: function(mouse) {
                if (dragging)
                    send(true, mouse);
            }
            onReleased: function(mouse) {
                if (mouse.button !== Qt.LeftButton || !dragging)
                    return;
                dragging = false;
                send(false, mouse);
            }
            onCanceled: {
                if (dragging)
                    send(false, touch.mapFromGlobal(0, 0));
                dragging = false;
            }

            onWheel: function(wheel) {
                wheel.accepted = true;
                if (dragging)
                    return;
                var precise = wheel.pixelDelta.x !== 0 || wheel.pixelDelta.y !== 0;
                var dx = precise ? wheel.pixelDelta.x / width : wheel.angleDelta.x / 120 * 0.08;
                var dy = precise ? wheel.pixelDelta.y / height : wheel.angleDelta.y / 120 * 0.08;
                if (!wheeling)
                    startWheel(wheel.x / width, wheel.y / height);
                var x = wheelX + dx, y = wheelY + dy;
                if (x < 0.08 || x > 0.92 || y < 0.1 || y > 0.9) {
                    // No room left: lift the finger and go on from the opposite side
                    endWheel();
                    startWheel(dx > 0 ? 0.2 : dx < 0 ? 0.8 : wheelX,
                               dy > 0 ? 0.25 : dy < 0 ? 0.75 : wheelY);
                    x = wheelX + dx;
                    y = wheelY + dy;
                }
                wheelX = Math.max(0.05, Math.min(0.95, x));
                wheelY = Math.max(0.08, Math.min(0.92, y));
                root.ctrl.screen_touch(true, wheelX, wheelY);
                wheelIdle.restart();
            }

            Timer {
                id: wheelIdle
                interval: 90
                onTriggered: touch.endWheel()
            }
        }
    }
}
