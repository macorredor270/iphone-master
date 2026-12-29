import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

ColumnLayout {
    id: root

    required property var uiTheme
    required property var ctrl

    property int subTab: 0 // 0=Cuenta, 1=Fotos, 2=Drive, 3=Dispositivos
    property var storageData: {
        try {
            var s = root.ctrl.icloud_storage_json || "";
            return s !== "" ? JSON.parse(s) : null;
        } catch (e) { return null; }
    }
    property var devicesList: {
        try { return JSON.parse(root.ctrl.icloud_devices_json || "[]"); }
        catch (e) { return []; }
    }
    property var photosList: {
        try { return JSON.parse(root.ctrl.icloud_photos_json || "[]"); }
        catch (e) { return []; }
    }
    property var driveList: {
        try { return JSON.parse(root.ctrl.icloud_drive_json || "[]"); }
        catch (e) { return []; }
    }

    property string selectedDevice: ""
    onDevicesListChanged: {
        for (var i = 0; selectedDevice === "" && i < devicesList.length; i++) {
            if (devicesList[i].location)
                selectedDevice = devicesList[i].id;
        }
    }

    // Live positions, only while they are on screen
    Timer {
        property int round: 0
        interval: round < 2 ? 3000 : 10000
        repeat: true
        triggeredOnStart: true
        running: root.visible && root.subTab === 3 && root.ctrl.icloud_logged_in
        onRunningChanged: round = 0
        onTriggered: {
            round++;
            root.ctrl.icloud_refresh_devices();
        }
    }

    function ago(ms) {
        var s = Math.max(0, Math.round((Date.now() - ms) / 1000));
        if (s < 60) return "hace " + s + " s";
        if (s < 3600) return "hace " + Math.round(s / 60) + " min";
        if (s < 86400) return "hace " + Math.round(s / 3600) + " h";
        return "hace " + Math.round(s / 86400) + " días";
    }

    function deviceDetails(d) {
        var parts = [d.model];
        if (d.battery_percent >= 0)
            parts.push("Batería " + d.battery_percent + "%" + (d.battery_status === "Charging" ? " (cargando)" : ""));
        if (!d.online)
            parts.push("Sin conexión");
        if (d.location)
            parts.push("±" + Math.round(d.location.accuracy) + " m, " + ago(d.location.timestamp));
        else
            parts.push("Sin ubicación");
        return parts.join(" · ");
    }

    Layout.fillWidth: true
    spacing: uiTheme.space6

    // Header
    RowLayout {
        Layout.fillWidth: true
        spacing: root.uiTheme.space4

        ColumnLayout {
            Layout.fillWidth: true
            spacing: root.uiTheme.space1

            Text {
                text: root.ctrl.icloud_logged_in ? root.ctrl.icloud_user_name : "Cuenta de Apple"
                color: root.uiTheme.text
                font.family: root.uiTheme.display
                font.pixelSize: root.uiTheme.page
                font.weight: Font.DemiBold
            }

            Text {
                Layout.fillWidth: true
                text: root.ctrl.icloud_logged_in
                      ? (root.ctrl.icloud_apple_id + " · " + root.ctrl.icloud_plan_label)
                      : root.ctrl.icloud_status
                color: root.uiTheme.textMuted
                font.family: root.uiTheme.family
                font.pixelSize: root.uiTheme.body
                wrapMode: Text.Wrap
            }
        }

        RowLayout {
            Layout.alignment: Qt.AlignTop
            spacing: root.uiTheme.space2

            TextButton {
                theme: root.uiTheme
                visible: root.ctrl.icloud_logged_in
                enabled: !root.ctrl.icloud_busy
                text: root.ctrl.icloud_busy ? "Sincronizando" : "Actualizar"
                onClicked: root.ctrl.icloud_refresh_all()
            }

            TextButton {
                theme: root.uiTheme
                visible: root.ctrl.icloud_logged_in
                destructive: true
                text: "Cerrar sesión"
                onClicked: root.ctrl.icloud_logout()
            }
        }
    }

    // ─────────────────────────── LOGIN / 2FA FORM ───────────────────────────
    ColumnLayout {
        visible: !root.ctrl.icloud_logged_in
        Layout.fillWidth: true
        spacing: root.uiTheme.space4

        SectionGroup {
            theme: root.uiTheme
            title: root.ctrl.icloud_needs_2fa ? "Verificación en dos factores (2FA)" : "Iniciar sesión en iCloud"
            note: "SRP-6a · sesión local 0600"

            // Email row
            Item {
                visible: !root.ctrl.icloud_needs_2fa
                Layout.fillWidth: true
                implicitHeight: root.uiTheme.row

                Rectangle { width: parent.width; height: 1; color: root.uiTheme.line }

                RowLayout {
                    anchors.fill: parent
                    spacing: root.uiTheme.space4

                    Text {
                        Layout.preferredWidth: 160
                        text: "Apple ID (correo)"
                        color: root.uiTheme.text
                        font.family: root.uiTheme.family
                        font.pixelSize: root.uiTheme.body
                    }

                    Rectangle {
                        Layout.fillWidth: true
                        height: root.uiTheme.controlHeight
                        radius: root.uiTheme.radiusControl
                        color: root.uiTheme.sidebar
                        border.color: emailField.activeFocus ? root.uiTheme.outline : root.uiTheme.line

                        TextInput {
                            id: emailField
                            anchors.fill: parent
                            anchors.leftMargin: 10
                            anchors.rightMargin: 10
                            verticalAlignment: TextInput.AlignVCenter
                            color: root.uiTheme.text
                            font.family: root.uiTheme.family
                            font.pixelSize: root.uiTheme.body
                            clip: true
                            Text {
                                visible: emailField.text === ""
                                text: "nombre@icloud.com"
                                color: root.uiTheme.textFaint
                                font: emailField.font
                                anchors.verticalCenter: parent.verticalCenter
                            }
                        }
                    }
                }
            }

            // Password row
            Item {
                visible: !root.ctrl.icloud_needs_2fa
                Layout.fillWidth: true
                implicitHeight: root.uiTheme.row

                Rectangle { width: parent.width; height: 1; color: root.uiTheme.line }

                RowLayout {
                    anchors.fill: parent
                    spacing: root.uiTheme.space4

                    Text {
                        Layout.preferredWidth: 160
                        text: "Contraseña"
                        color: root.uiTheme.text
                        font.family: root.uiTheme.family
                        font.pixelSize: root.uiTheme.body
                    }

                    Rectangle {
                        Layout.fillWidth: true
                        height: root.uiTheme.controlHeight
                        radius: root.uiTheme.radiusControl
                        color: root.uiTheme.sidebar
                        border.color: passField.activeFocus ? root.uiTheme.outline : root.uiTheme.line

                        TextInput {
                            id: passField
                            anchors.fill: parent
                            anchors.leftMargin: 10
                            anchors.rightMargin: 10
                            verticalAlignment: TextInput.AlignVCenter
                            echoMode: TextInput.Password
                            color: root.uiTheme.text
                            font.family: root.uiTheme.family
                            font.pixelSize: root.uiTheme.body
                            clip: true
                            Keys.onReturnPressed: {
                                if (!root.ctrl.icloud_busy)
                                    root.ctrl.icloud_login(emailField.text.trim(), passField.text);
                            }
                        }
                    }
                }
            }

            // 2FA 6-digit code row
            Item {
                visible: root.ctrl.icloud_needs_2fa
                Layout.fillWidth: true
                implicitHeight: root.uiTheme.row

                Rectangle { width: parent.width; height: 1; color: root.uiTheme.line }

                RowLayout {
                    anchors.fill: parent
                    spacing: root.uiTheme.space4

                    Text {
                        Layout.preferredWidth: 160
                        text: "Código de 6 dígitos"
                        color: root.uiTheme.text
                        font.family: root.uiTheme.family
                        font.pixelSize: root.uiTheme.body
                    }

                    Rectangle {
                        Layout.fillWidth: true
                        height: root.uiTheme.controlHeight
                        radius: root.uiTheme.radiusControl
                        color: root.uiTheme.sidebar
                        border.color: codeField.activeFocus ? root.uiTheme.outline : root.uiTheme.line

                        TextInput {
                            id: codeField
                            anchors.fill: parent
                            anchors.leftMargin: 10
                            anchors.rightMargin: 10
                            verticalAlignment: TextInput.AlignVCenter
                            color: root.uiTheme.text
                            font.family: root.uiTheme.mono
                            font.pixelSize: root.uiTheme.body
                            maximumLength: 8
                            Keys.onReturnPressed: {
                                if (!root.ctrl.icloud_busy)
                                    root.ctrl.icloud_submit_2fa(codeField.text.trim());
                            }
                        }
                    }
                }
            }
        }

        RowLayout {
            Layout.fillWidth: true
            spacing: root.uiTheme.space2

            Text {
                Layout.fillWidth: true
                text: "Tu contraseña nunca se guarda ni se envía en texto plano (protocolo criptográfico SRP-6a)."
                color: root.uiTheme.textFaint
                font.family: root.uiTheme.family
                font.pixelSize: root.uiTheme.small
                wrapMode: Text.Wrap
            }

            TextButton {
                theme: root.uiTheme
                visible: !root.ctrl.icloud_needs_2fa
                primary: true
                enabled: !root.ctrl.icloud_busy && emailField.text.trim() !== "" && passField.text !== ""
                text: root.ctrl.icloud_busy ? "Autenticando..." : "Iniciar sesión"
                onClicked: root.ctrl.icloud_login(emailField.text.trim(), passField.text)
            }

            TextButton {
                theme: root.uiTheme
                visible: root.ctrl.icloud_needs_2fa
                text: "Volver"
                onClicked: {
                    codeField.text = "";
                    root.ctrl.icloud_cancel_2fa();
                }
            }

            TextButton {
                theme: root.uiTheme
                visible: root.ctrl.icloud_needs_2fa
                enabled: !root.ctrl.icloud_busy
                text: "Reenviar código"
                onClicked: root.ctrl.icloud_resend_2fa()
            }

            TextButton {
                theme: root.uiTheme
                visible: root.ctrl.icloud_needs_2fa
                enabled: !root.ctrl.icloud_busy
                text: "Enviar SMS"
                onClicked: root.ctrl.icloud_send_sms()
            }

            TextButton {
                theme: root.uiTheme
                visible: root.ctrl.icloud_needs_2fa
                primary: true
                enabled: !root.ctrl.icloud_busy && codeField.text.trim().length >= 6
                text: root.ctrl.icloud_busy ? "Verificando..." : "Verificar código"
                onClicked: root.ctrl.icloud_submit_2fa(codeField.text.trim())
            }
        }
    }

    // ─────────────────────────── AUTHENTICATED CONTENT ───────────────────────────
    ColumnLayout {
        visible: root.ctrl.icloud_logged_in
        Layout.fillWidth: true
        spacing: root.uiTheme.space6

        // Minimal sub-navigation bar
        RowLayout {
            Layout.fillWidth: true
            spacing: root.uiTheme.space2

            Repeater {
                model: ["Cuenta y cuota", "Fotos iCloud", "iCloud Drive", "Dispositivos"]

                TextButton {
                    required property int index
                    required property string modelData
                    theme: root.uiTheme
                    primary: root.subTab === index
                    text: modelData
                    onClicked: {
                        root.subTab = index;
                        if (index === 1 && root.photosList.length === 0)
                            root.ctrl.icloud_load_photos(false);
                        else if (index === 2 && root.driveList.length === 0)
                            root.ctrl.icloud_browse_drive("");
                    }
                }
            }
        }

        Text {
            visible: root.ctrl.icloud_notice !== ""
            Layout.fillWidth: true
            text: root.ctrl.icloud_notice
            textFormat: Text.PlainText
            color: root.uiTheme.warning
            font.family: root.uiTheme.family
            font.pixelSize: root.uiTheme.body
            wrapMode: Text.Wrap
        }

        // SUB-TAB 0: Account & Storage Quota
        ColumnLayout {
            visible: root.subTab === 0
            Layout.fillWidth: true
            spacing: root.uiTheme.space6

            SectionGroup {
                theme: root.uiTheme
                title: "Almacenamiento y plan iCloud"
                note: root.storageData ? (root.storageData.used_text + " / " + root.storageData.total_text) : ""

                RuledRow {
                    theme: root.uiTheme
                    label: "Plan activo"
                    value: root.ctrl.icloud_plan_label
                    valueColor: root.uiTheme.text
                }

                RuledRow {
                    theme: root.uiTheme
                    visible: root.storageData !== null
                    label: "Uso total"
                    showMeter: true
                    meterPercent: root.storageData ? root.storageData.used_percent : 0
                    meterColor: (root.storageData && root.storageData.used_percent > 90) ? root.uiTheme.critical : root.uiTheme.text
                    value: root.storageData ? (root.storageData.used_percent.toFixed(1) + "% · libre " + root.storageData.available_text) : "—"
                }

                Repeater {
                    model: root.storageData ? root.storageData.categories : []

                    RuledRow {
                        required property var modelData
                        theme: root.uiTheme
                        label: modelData.label
                        showMeter: true
                        meterPercent: modelData.percent
                        value: modelData.text
                    }
                }
            }

            SectionGroup {
                theme: root.uiTheme
                title: "Suscripciones y facturación"

                Item {
                    Layout.fillWidth: true
                    implicitHeight: 54
                    Rectangle { width: parent.width; height: 1; color: root.uiTheme.line }
                    RowLayout {
                        anchors.fill: parent
                        spacing: root.uiTheme.space3
                        ColumnLayout {
                            Layout.fillWidth: true
                            spacing: 2
                            Text {
                                text: "Gestionar Apple One, App Store y pagos"
                                color: root.uiTheme.text
                                font.family: root.uiTheme.family
                                font.pixelSize: root.uiTheme.body
                            }
                            Text {
                                text: "Apple protege la facturación fuera de la API web; abre tu portal oficial."
                                color: root.uiTheme.textFaint
                                font.family: root.uiTheme.family
                                font.pixelSize: root.uiTheme.small
                            }
                        }
                        TextButton {
                            theme: root.uiTheme
                            text: "Abrir account.apple.com"
                            onClicked: Qt.openUrlExternally("https://account.apple.com")
                        }
                    }
                }
            }
        }

        // SUB-TAB 1: iCloud Photos
        ColumnLayout {
            visible: root.subTab === 1
            Layout.fillWidth: true
            spacing: root.uiTheme.space4

            RowLayout {
                Layout.fillWidth: true
                Text {
                    Layout.fillWidth: true
                    text: root.photosList.length + " de " + root.ctrl.icloud_photos_total + " fotos en iCloud. Pulsa una para descargarla."
                    color: root.uiTheme.textMuted
                    font.family: root.uiTheme.family
                    font.pixelSize: root.uiTheme.small
                }
                TextButton {
                    theme: root.uiTheme
                    text: "Recargar fotos"
                    enabled: !root.ctrl.icloud_busy
                    onClicked: root.ctrl.icloud_load_photos(false)
                }
            }

            Item {
                visible: root.photosList.length === 0
                Layout.fillWidth: true
                implicitHeight: 96
                Rectangle { width: parent.width; height: 1; color: root.uiTheme.line }
                Text {
                    anchors.centerIn: parent
                    text: root.ctrl.icloud_busy ? "Cargando fotos desde iCloud..." : "Sin fotos cargadas. Pulsa Recargar fotos."
                    color: root.uiTheme.textMuted
                    font.family: root.uiTheme.family
                    font.pixelSize: root.uiTheme.body
                }
            }

            GridLayout {
                Layout.fillWidth: true
                columns: 4
                columnSpacing: root.uiTheme.space2
                rowSpacing: root.uiTheme.space2

                Repeater {
                    model: root.photosList

                    Rectangle {
                        id: photoTile
                        required property var modelData
                        Layout.fillWidth: true
                        implicitHeight: 146
                        radius: root.uiTheme.radiusControl
                        color: root.uiTheme.sidebar
                        border.color: tileMouse.containsMouse ? root.uiTheme.outline : root.uiTheme.line
                        clip: true

                        Image {
                            anchors.fill: parent
                            source: photoTile.modelData.thumb_local !== "" ? photoTile.modelData.thumb_local : ""
                            fillMode: Image.PreserveAspectCrop
                            smooth: true
                            asynchronous: true
                        }

                        Rectangle {
                            anchors.bottom: parent.bottom
                            width: parent.width
                            height: 28
                            color: "#CC0e0e0f"

                            RowLayout {
                                anchors.fill: parent
                                anchors.leftMargin: 6
                                anchors.rightMargin: 6
                                Text {
                                    Layout.fillWidth: true
                                    text: photoTile.modelData.filename
                                    color: root.uiTheme.text
                                    font.family: root.uiTheme.mono
                                    font.pixelSize: 10
                                    elide: Text.ElideMiddle
                                }
                            }
                        }

                        MouseArea {
                            id: tileMouse
                            anchors.fill: parent
                            hoverEnabled: true
                            cursorShape: Qt.PointingHandCursor
                            onClicked: root.ctrl.icloud_download_photo(
                                           photoTile.modelData.download_url,
                                           photoTile.modelData.filename
                                       )
                        }
                    }
                }
            }
        }

        TextButton {
            visible: root.subTab === 1 && root.photosList.length < root.ctrl.icloud_photos_total
            Layout.alignment: Qt.AlignHCenter
            theme: root.uiTheme
            enabled: !root.ctrl.icloud_busy
            text: root.ctrl.icloud_busy ? "Cargando..." : "Ver más"
            onClicked: root.ctrl.icloud_load_photos(true)
        }

        // SUB-TAB 2: iCloud Drive
        SectionGroup {
            visible: root.subTab === 2
            theme: root.uiTheme
            title: "iCloud Drive"
            note: root.driveList.length + " elementos"

            Item {
                Layout.fillWidth: true
                implicitHeight: 38
                RowLayout {
                    anchors.fill: parent
                    TextButton {
                        theme: root.uiTheme
                        text: "Raíz de Drive"
                        onClicked: root.ctrl.icloud_browse_drive("")
                    }
                    Item { Layout.fillWidth: true }
                }
            }

            Item {
                visible: root.driveList.length === 0
                Layout.fillWidth: true
                implicitHeight: 88
                Rectangle { width: parent.width; height: 1; color: root.uiTheme.line }
                Text {
                    anchors.centerIn: parent
                    text: root.ctrl.icloud_busy ? "Cargando iCloud Drive..." : "Carpeta vacía o sin sincronizar."
                    color: root.uiTheme.textMuted
                    font.family: root.uiTheme.family
                    font.pixelSize: root.uiTheme.body
                }
            }

            Repeater {
                model: root.driveList

                Item {
                    id: dRow
                    required property var modelData
                    Layout.fillWidth: true
                    implicitHeight: root.uiTheme.row

                    Rectangle { width: parent.width; height: 1; color: root.uiTheme.line }

                    RowLayout {
                        anchors.fill: parent
                        spacing: root.uiTheme.space3

                        Image {
                            source: "qrc:/icons/file.svg"
                            sourceSize.width: 15
                            sourceSize.height: 15
                            width: 15
                            height: 15
                            opacity: dRow.modelData.is_folder ? 0.9 : 0.55
                        }

                        Text {
                            Layout.fillWidth: true
                            text: dRow.modelData.name
                            color: root.uiTheme.text
                            font.family: root.uiTheme.family
                            font.pixelSize: root.uiTheme.body
                            font.weight: dRow.modelData.is_folder ? Font.DemiBold : Font.Normal
                            elide: Text.ElideMiddle
                        }

                        Text {
                            text: dRow.modelData.size_text
                            color: root.uiTheme.textMuted
                            font.family: root.uiTheme.family
                            font.pixelSize: root.uiTheme.small
                            font.features: root.uiTheme.tabular
                        }

                        TextButton {
                            theme: root.uiTheme
                            text: dRow.modelData.is_folder ? "Abrir" : "Descargar"
                            onClicked: {
                                if (dRow.modelData.is_folder) {
                                    root.ctrl.icloud_browse_drive(dRow.modelData.drivewsid);
                                } else {
                                    root.ctrl.icloud_download_drive_file(
                                        dRow.modelData.docwsid,
                                        dRow.modelData.zone,
                                        dRow.modelData.name
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }

        // SUB-TAB 3: Devices / Find My
        MapView {
            visible: root.subTab === 3
            Layout.fillWidth: true
            implicitHeight: 380
            uiTheme: root.uiTheme
            ctrl: root.ctrl
            devices: root.devicesList
            selectedId: root.selectedDevice
            onPicked: function(id) { root.selectedDevice = id; }
        }

        SectionGroup {
            visible: root.subTab === 3
            theme: root.uiTheme
            title: "Dispositivos en tu cuenta"
            note: root.devicesList.length + " vinculados"

            Item {
                visible: root.devicesList.length === 0
                Layout.fillWidth: true
                implicitHeight: 88
                Rectangle { width: parent.width; height: 1; color: root.uiTheme.line }
                Text {
                    anchors.centerIn: parent
                    text: root.ctrl.icloud_busy ? "Consultando dispositivos..." : "No se han encontrado dispositivos en Buscar."
                    color: root.uiTheme.textMuted
                    font.family: root.uiTheme.family
                    font.pixelSize: root.uiTheme.body
                }
            }

            Repeater {
                model: root.devicesList

                Item {
                    id: devRow
                    required property var modelData
                    Layout.fillWidth: true
                    implicitHeight: 54

                    Rectangle {
                        anchors.fill: parent
                        anchors.leftMargin: -root.uiTheme.space2
                        anchors.rightMargin: -root.uiTheme.space2
                        radius: root.uiTheme.radiusControl
                        color: devRow.modelData.id === root.selectedDevice ? root.uiTheme.hover : "transparent"
                    }
                    Rectangle { width: parent.width; height: 1; color: root.uiTheme.line }

                    MouseArea {
                        anchors.fill: parent
                        enabled: devRow.modelData.location !== null
                        cursorShape: enabled ? Qt.PointingHandCursor : Qt.ArrowCursor
                        onClicked: root.selectedDevice = devRow.modelData.id
                    }

                    RowLayout {
                        anchors.fill: parent
                        spacing: root.uiTheme.space3

                        Rectangle {
                            width: 6
                            height: 6
                            radius: 3
                            color: devRow.modelData.online ? root.uiTheme.positive : root.uiTheme.textFaint
                        }

                        ColumnLayout {
                            Layout.fillWidth: true
                            spacing: 2
                            Text {
                                text: devRow.modelData.name
                                color: root.uiTheme.text
                                font.family: root.uiTheme.family
                                font.pixelSize: root.uiTheme.body
                                font.weight: Font.DemiBold
                            }
                            Text {
                                Layout.fillWidth: true
                                elide: Text.ElideRight
                                text: root.deviceDetails(devRow.modelData)
                                color: root.uiTheme.textMuted
                                font.family: root.uiTheme.family
                                font.pixelSize: root.uiTheme.small
                                font.features: root.uiTheme.tabular
                            }
                        }

                        TextButton {
                            theme: root.uiTheme
                            text: "Hacer sonar"
                            enabled: devRow.modelData.can_ring
                            onClicked: root.ctrl.icloud_play_sound(devRow.modelData.id, devRow.modelData.name, devRow.modelData.online)
                        }
                    }
                }
            }
        }
    }
}
