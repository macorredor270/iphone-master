import QtQuick
import QtQuick.Layouts

ColumnLayout {
    id: root

    required property var uiTheme
    required property var ctrl
    property real room: 420
    readonly property bool working: chat.running
    property string status: ""
    property bool answering: false

    function ask() {
        var prompt = question.text.trim();
        if (prompt === "" || answering || status !== "available")
            return;
        messages.append({ mine: true, words: prompt });
        messages.append({ mine: false, words: "…" });
        question.clear();
        answering = true;
        chat.send({ prompt: prompt });
        view.positionViewAtEnd();
    }
    function finish(problem) {
        if (problem && messages.count > 0)
            messages.setProperty(messages.count - 1, "words", problem);
        answering = false;
    }

    spacing: uiTheme.space4
    Component.onCompleted: chat.start()

    ListModel { id: messages }

    property LabOp chat: LabOp {
        ctrl: root.ctrl
        op: "ai"
        onReceived: function(value) {
            if (value.status !== undefined) {
                root.status = value.status;
            } else if (value.text !== undefined && messages.count > 0) {
                messages.setProperty(messages.count - 1, "words", value.text);
                view.positionViewAtEnd();
            } else if (value.done) {
                root.finish("");
            } else if (value.error !== undefined) {
                root.finish(value.error);
            }
        }
        onRunningChanged: {
            root.status = "";
            if (!running && root.answering)
                root.finish("Se cortó la conexión con el iPhone");
        }
    }
    property LabOp install: LabOp {
        ctrl: root.ctrl
        op: "ai_install"
        onFinished: root.chat.start()
    }
    property bool copied: false
    property LabOp container: LabOp {
        ctrl: root.ctrl
        op: "ai_container"
        onFinished: root.copied = true
    }

    RowLayout {
        Layout.fillWidth: true
        spacing: root.uiTheme.space2

        LabNote {
            theme: root.uiTheme
            op: root.install.running || root.install.error !== "" ? root.install : root.chat
            idle: root.status === "available" ? "Conectado. Todo se procesa dentro del iPhone; deja abierta la app compañera."
                  : root.status !== "" ? root.status : root.chat.running ? "Abriendo la app compañera..." : ""
        }
        TextButton {
            theme: root.uiTheme
            visible: root.chat.running && messages.count > 0
            text: root.answering ? "Parar" : "Conversación nueva"
            onClicked: {
                if (root.answering) {
                    root.chat.send({ cancel: true });
                } else {
                    root.chat.send({ reset: true });
                    messages.clear();
                }
            }
        }
        TextButton {
            theme: root.uiTheme
            visible: !root.chat.running && !root.install.running
            text: "Conectar"
            onClicked: root.chat.start()
        }
        TextButton {
            theme: root.uiTheme
            visible: !root.chat.running && !root.install.running
            enabled: !root.container.running
            text: "Usar LiveContainer"
            onClicked: root.container.start()
        }
        TextButton {
            theme: root.uiTheme
            visible: !root.chat.running
            enabled: !root.install.running
            primary: true
            text: root.install.running ? "Instalando..." : "Instalar compañera"
            onClicked: root.install.start()
        }
    }
    LabNote {
        visible: !root.chat.running && (root.copied || root.container.error !== "")
        theme: root.uiTheme
        op: root.container
        idle: "Copiada. En el iPhone abre LiveContainer, pulsa + y elige companion.ipa en «En mi iPhone › LiveContainer». Ábrela allí, con JIT si te lo pide, y pulsa Conectar."
    }
    LabNote {
        visible: !root.chat.running
        theme: root.uiTheme
        idle: "Apple solo deja usar su modelo a una app dentro del iPhone. La compañera (170 KB) se firma con tu cuenta de desarrollador de xtool, donde queda registrada, y solo escucha por el cable. Con LiveContainer no se registra nada."
    }

    ListView {
        id: view
        Layout.fillWidth: true
        implicitHeight: Math.max(240, root.room - 80)
        clip: true
        spacing: root.uiTheme.space3
        boundsBehavior: Flickable.StopAtBounds
        model: messages

        delegate: Item {
            id: bubble
            required property bool mine
            required property string words
            width: ListView.view.width
            height: box.height

            Rectangle {
                id: box
                anchors.right: bubble.mine ? parent.right : undefined
                width: Math.min(words.implicitWidth, parent.width * 0.8 - 24) + 24
                height: words.height + 16
                radius: root.uiTheme.radiusWindow
                color: bubble.mine ? root.uiTheme.track : root.uiTheme.surface

                TextEdit {
                    id: words
                    x: 12
                    y: 8
                    width: parent.width - 24
                    // Without this, an image in the answer would be downloaded.
                    text: bubble.words.replace(/!\[/g, "[")
                    textFormat: bubble.mine ? TextEdit.PlainText : TextEdit.MarkdownText
                    readOnly: true
                    selectByMouse: true
                    color: root.uiTheme.text
                    selectionColor: root.uiTheme.outline
                    font.family: root.uiTheme.family
                    font.pixelSize: root.uiTheme.body
                    wrapMode: TextEdit.Wrap
                }
            }
        }
    }

    RowLayout {
        Layout.fillWidth: true
        spacing: root.uiTheme.space2

        Field {
            id: question
            theme: root.uiTheme
            Layout.fillWidth: true
            enabled: root.status === "available"
            placeholderText: "Escribe al modelo de tu iPhone"
            onAccepted: root.ask()
        }
        TextButton {
            theme: root.uiTheme
            primary: true
            enabled: root.status === "available" && !root.answering && question.text.trim() !== ""
            text: "Enviar"
            onClicked: root.ask()
        }
    }
}
