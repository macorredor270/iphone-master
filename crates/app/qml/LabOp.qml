import QtQuick

// One operation of the Extra page: starts it, gives it orders and keeps its state.
QtObject {
    id: root

    required property var ctrl
    required property string op
    property bool running: false
    property bool stopping: false
    property string error: ""
    property string message: ""

    signal received(var value)
    signal finished(var value)

    function start(args) {
        error = "";
        message = "";
        running = true;
        ctrl.lab(op, JSON.stringify(args || {}));
    }
    // A new order for an operation that is running.
    function send(args) {
        if (running && !stopping)
            ctrl.lab(op, JSON.stringify(args));
    }
    function stop() {
        if (!running)
            return;
        stopping = true;
        ctrl.lab_stop(op);
    }

    Component.onDestruction: if (running) ctrl.lab_stop(op)

    property Connections link: Connections {
        target: root.ctrl
        function onLab_event(op, kind, json) {
            if (op !== root.op || !root.running)
                return;
            var value = JSON.parse(json);
            if (kind === "error") {
                root.error = value;
            } else if (value.message !== undefined) {
                root.message = value.message;
            }
            if (kind === "data") {
                root.received(value);
                return;
            }
            root.running = false;
            root.stopping = false;
            if (kind === "done")
                root.finished(value);
        }
    }
}
