import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import QtQuick.Dialogs
import com.iphonemaster.app 1.0

ApplicationWindow {
    id: root

    width: 1020
    height: 700
    minimumWidth: 860
    minimumHeight: 560
    visible: true
    title: "iPhone Master"
    color: uiTheme.window

    readonly property alias appTheme: uiTheme
    readonly property alias deviceCtrl: ctrl

    Theme {
        id: uiTheme
    }

    DeviceController {
        id: ctrl
        Component.onCompleted: start_monitoring()
    }

    // Closing the app in the middle of a restore would leave the phone without a system.
    onClosing: function(close) {
        if (ctrl.restoring) {
            close.accepted = false;
            currentPage = "overview";
        }
    }

    property int normalVisibility: Window.Windowed
    readonly property bool phoneFullScreen: screenPage.fullScreen
    onPhoneFullScreenChanged: {
        if (phoneFullScreen) {
            normalVisibility = visibility;
            visibility = Window.FullScreen;
        } else {
            visibility = normalVisibility;
        }
    }

    FileDialog {
        id: ipaDialog
        title: "Seleccionar paquete .ipa"
        nameFilters: ["Paquetes iOS (*.ipa)", "Todos los archivos (*)"]
        onAccepted: ctrl.install_ipa(selectedFile.toString())
    }

    TextEdit {
        id: clipboardHelper
        visible: false
    }

    function copyToClipboard(str) {
        clipboardHelper.text = str;
        clipboardHelper.selectAll();
        clipboardHelper.copy();
    }

    property var ipaQueue: []

    function take(urls) {
        var isApp = url => url.toLowerCase().endsWith(".ipa");
        var apps = urls.filter(isApp), files = urls.filter(url => !isApp(url));
        if (apps.length > 0) {
            currentPage = "apps";
            ipaQueue = ipaQueue.concat(apps);
            installNext();
        }
        if (files.length === 0)
            return;
        var peers = airdropPage.peersList;
        if (peers.length === 1) {
            airdropPage.sendTo(peers[0], files);
            return;
        }
        airdropPage.pendingFiles = files;
        currentPage = "airdrop";
        if (ctrl.airdrop_running)
            ctrl.airdrop_browse();
    }
    function installNext() {
        if (ctrl.ipa_busy || ipaQueue.length === 0)
            return;
        var next = ipaQueue[0];
        ipaQueue = ipaQueue.slice(1);
        ctrl.install_ipa(next);
    }

    Connections {
        target: ctrl
        function onIpa_busyChanged() { Qt.callLater(root.installNext); }
    }

    readonly property var navGroups: [
        [
            { id: "overview", label: "Resumen",      icon: "info" },
            { id: "screen",   label: "Pantalla",     icon: "display" },
            { id: "airdrop",  label: "AirDrop",      icon: "wifi" },
            { id: "apps",     label: "Aplicaciones", icon: "download" },
            { id: "files",    label: "Archivos",     icon: "file" },
            { id: "backups",  label: "Copias",       icon: "shield" }
        ],
        [
            { id: "account",  label: "Cuenta Apple", icon: "lock" },
            { id: "console",  label: "Consola",      icon: "terminal" }
        ]
    ]

    readonly property var pageOrder: ["overview", "screen", "airdrop", "apps", "files", "backups", "account", "console", "extra"]
    property string currentPage: "overview"
    property Item markedRow: null

    function movePage(delta) {
        var idx = pageOrder.indexOf(currentPage);
        var next = Math.max(0, Math.min(pageOrder.length - 1, idx + delta));
        currentPage = pageOrder[next];
    }

    onCurrentPageChanged: {
        if (currentPage === "files" && ctrl.connected && ctrl.files_json === "[]") {
            ctrl.afc_browse(ctrl.afc_path);
        } else if (currentPage === "backups") {
            ctrl.refresh_backups();
        } else if (currentPage === "airdrop") {
            ctrl.airdrop_probe();
        }
    }

    FocusScope {
        anchors.fill: parent
        focus: true

        Keys.onUpPressed: root.movePage(-1)
        Keys.onDownPressed: root.movePage(1)
        Keys.onPressed: function(event) {
            if ((event.modifiers & Qt.ControlModifier) && event.key === Qt.Key_R) {
                ctrl.refresh_device();
                event.accepted = true;
            }
        }

        // Below the pages, so the areas they have for themselves come first.
        DropArea {
            id: windowDrop
            anchors.fill: parent
            onDropped: function(drop) { root.take(drop.urls.map(String)); }
        }

        // ───────────────────────────── SIDEBAR ─────────────────────────────
        Rectangle {
            id: sidebar
            width: 220
            height: parent.height
            color: uiTheme.sidebar

            Item {
                id: brandArea
                anchors.top: parent.top
                anchors.left: parent.left
                anchors.right: parent.right
                height: 64

                RowLayout {
                    anchors.fill: parent
                    anchors.leftMargin: uiTheme.space4
                    anchors.rightMargin: uiTheme.space4
                    spacing: uiTheme.space3

                    Image {
                        source: "qrc:/icons/mac-iso.svg"
                        sourceSize.width: 44
                        sourceSize.height: 58
                        width: 20
                        height: 26
                        fillMode: Image.PreserveAspectFit
                        smooth: true
                    }

                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 1

                        Text {
                            Layout.fillWidth: true
                            text: ctrl.connected ? ctrl.device_name : "iPhone Master"
                            color: uiTheme.text
                            font.family: uiTheme.family
                            font.pixelSize: uiTheme.body
                            font.weight: Font.DemiBold
                            elide: Text.ElideRight
                        }

                        RowLayout {
                            spacing: 6

                            Rectangle {
                                width: 6
                                height: 6
                                radius: 3
                                color: ctrl.connected
                                       ? (ctrl.paired ? uiTheme.positive : uiTheme.warning)
                                       : uiTheme.textFaint
                            }

                            Text {
                                Layout.fillWidth: true
                                text: ctrl.connected
                                      ? (ctrl.connection_type + (ctrl.battery_level > 0 ? (" · " + ctrl.battery_level + "%") : ""))
                                      : "Sin dispositivo"
                                color: uiTheme.textMuted
                                font.family: uiTheme.family
                                font.pixelSize: uiTheme.small
                                font.features: uiTheme.tabular
                                elide: Text.ElideRight
                            }
                        }
                    }
                }

                Rectangle {
                    anchors.bottom: parent.bottom
                    anchors.left: parent.left
                    anchors.right: parent.right
                    height: 1
                    color: uiTheme.line
                }
            }

            Flickable {
                id: navList
                anchors.top: brandArea.bottom
                anchors.bottom: extraRow.top
                anchors.left: parent.left
                anchors.right: parent.right
                clip: true
                boundsBehavior: Flickable.StopAtBounds
                contentHeight: navColumn.height + uiTheme.space3 * 2
                interactive: contentHeight > height

                Highlight {
                    theme: uiTheme
                    across: navColumn.width
                    extent: root.markedRow ? root.markedRow.height : 0
                    place: root.markedRow ? (navColumn.y + root.markedRow.parent.y + root.markedRow.y) : 0
                    shift: navColumn.x
                    visible: root.markedRow !== null
                }

                Column {
                    id: navColumn
                    x: uiTheme.space2
                    y: uiTheme.space3
                    width: parent.width - uiTheme.space2 * 2
                    spacing: uiTheme.space4

                    Repeater {
                        model: root.navGroups

                        Column {
                            id: navGroup
                            required property var modelData
                            width: navColumn.width
                            spacing: 2

                            Repeater {
                                model: navGroup.modelData

                                NavRow {
                                    required property var modelData
                                    theme: uiTheme
                                    width: navGroup.width
                                    text: modelData.label
                                    icon: modelData.icon
                                    selected: root.currentPage === modelData.id

                                    onClicked: root.currentPage = modelData.id
                                    Component.onCompleted: {
                                        if (selected)
                                            root.markedRow = this;
                                    }
                                    onSelectedChanged: {
                                        if (selected)
                                            root.markedRow = this;
                                    }
                                }
                            }
                        }
                    }
                }
            }

            Rectangle {
                anchors.fill: extraRow
                visible: extraRow.selected
                radius: uiTheme.radiusControl
                color: uiTheme.control
            }

            NavRow {
                id: extraRow
                anchors.bottom: sidebarFooter.top
                anchors.left: parent.left
                anchors.right: parent.right
                anchors.margins: uiTheme.space2
                theme: uiTheme
                text: "Extra"
                icon: "image"
                selected: root.currentPage === "extra"
                onClicked: root.currentPage = "extra"
                onSelectedChanged: if (selected) root.markedRow = null
            }

            Item {
                id: sidebarFooter
                anchors.bottom: parent.bottom
                anchors.left: parent.left
                anchors.right: parent.right
                height: 44

                Rectangle {
                    anchors.top: parent.top
                    width: parent.width
                    height: 1
                    color: uiTheme.line
                }

                RowLayout {
                    anchors.fill: parent
                    anchors.leftMargin: uiTheme.space4
                    anchors.rightMargin: uiTheme.space4
                    spacing: uiTheme.space2

                    Image {
                        source: "qrc:/icons/wired.svg"
                        sourceSize.width: 14
                        sourceSize.height: 14
                        width: 14
                        height: 14
                        opacity: ctrl.xtool_available ? 0.75 : 0.35
                    }

                    Text {
                        Layout.fillWidth: true
                        text: ctrl.xtool_available ? (ctrl.xtool_version) : "xtool no detectado"
                        color: uiTheme.textFaint
                        font.family: uiTheme.mono
                        font.pixelSize: 11
                        elide: Text.ElideRight
                    }
                }
            }

            Rectangle {
                anchors.right: parent.right
                width: 1
                height: parent.height
                color: uiTheme.line
            }
        }

        // ─────────────────────────── CONTENT CANVAS ───────────────────────────
        Flickable {
            id: scrollView
            anchors.left: sidebar.right
            anchors.right: parent.right
            anchors.top: parent.top
            anchors.bottom: parent.bottom
            clip: true
            boundsBehavior: Flickable.StopAtBounds
            contentHeight: pageContainer.height + uiTheme.space6 * 2

            ScrollBar.vertical: ScrollBar {
                policy: ScrollBar.AsNeeded
                contentItem: Rectangle {
                    implicitWidth: 4
                    radius: 2
                    color: uiTheme.track
                }
            }

            Item {
                id: pageContainer
                width: Math.min(root.currentPage === "screen" || root.currentPage === "console" ? 1100 : 680, scrollView.width - uiTheme.space6 * 2)
                x: Math.round((scrollView.width - width) / 2)
                height: pageStack.children[pageStack.currentIndex].implicitHeight

                property real slideOffset: 0
                y: uiTheme.space6 + slideOffset

                Connections {
                    target: root
                    function onCurrentPageChanged() {
                        scrollView.contentY = 0;
                        pageContainer.slideOffset = 12;
                        pageAnim.restart();
                    }
                }

                NumberAnimation {
                    id: pageAnim
                    target: pageContainer
                    property: "slideOffset"
                    to: 0
                    duration: uiTheme.pageSwitch
                    easing.type: uiTheme.easing
                }

                StackLayout {
                    id: pageStack
                    width: parent.width
                    currentIndex: root.pageOrder.indexOf(root.currentPage)

                    // ═══════════════ 0: RESUMEN ═══════════════
                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: uiTheme.space6

                        RowLayout {
                            Layout.fillWidth: true
                            spacing: uiTheme.space4

                            Image {
                                source: "qrc:/icons/mac-iso.svg"
                                sourceSize.width: 64
                                sourceSize.height: 84
                                width: 30
                                height: 39
                                fillMode: Image.PreserveAspectFit
                                smooth: true
                            }

                            ColumnLayout {
                                Layout.fillWidth: true
                                spacing: uiTheme.space1

                                Text {
                                    Layout.fillWidth: true
                                    text: ctrl.connected ? ctrl.device_name : "Dispositivo"
                                    color: uiTheme.text
                                    font.family: uiTheme.display
                                    font.pixelSize: uiTheme.page
                                    font.weight: Font.DemiBold
                                    elide: Text.ElideRight
                                }

                                Text {
                                    Layout.fillWidth: true
                                    text: ctrl.status_message
                                    color: uiTheme.textMuted
                                    font.family: uiTheme.family
                                    font.pixelSize: uiTheme.body
                                    wrapMode: Text.Wrap
                                }
                            }

                            RowLayout {
                                Layout.alignment: Qt.AlignTop
                                spacing: uiTheme.space2

                                TextButton {
                                    theme: uiTheme
                                    visible: ctrl.connected && !ctrl.paired
                                    primary: true
                                    text: "Confiar"
                                    onClicked: ctrl.pair_device()
                                }

                                TextButton {
                                    theme: uiTheme
                                    primary: !ctrl.connected || ctrl.paired
                                    text: ctrl.scanning ? "Escaneando" : "Actualizar"
                                    enabled: !ctrl.scanning
                                    onClicked: ctrl.refresh_device()
                                }

                                TextButton {
                                    theme: uiTheme
                                    visible: ctrl.connected && ctrl.paired
                                    destructive: true
                                    text: "Reiniciar"
                                    onClicked: ctrl.restart_device()
                                }
                            }
                        }

                        Item {
                            visible: !ctrl.connected
                            Layout.fillWidth: true
                            implicitHeight: 240

                            Rectangle {
                                anchors.top: parent.top
                                width: parent.width
                                height: 1
                                color: uiTheme.line
                            }

                            ColumnLayout {
                                anchors.centerIn: parent
                                spacing: uiTheme.space3

                                Image {
                                    Layout.alignment: Qt.AlignHCenter
                                    source: "qrc:/icons/mac-iso.svg"
                                    sourceSize.width: 96
                                    sourceSize.height: 126
                                    width: 36
                                    height: 48
                                    opacity: 0.18
                                    fillMode: Image.PreserveAspectFit
                                }

                                Text {
                                    Layout.alignment: Qt.AlignHCenter
                                    text: "Ningún iPhone o iPad conectado"
                                    color: uiTheme.text
                                    font.family: uiTheme.family
                                    font.pixelSize: uiTheme.title
                                    font.weight: Font.DemiBold
                                }

                                Text {
                                    Layout.alignment: Qt.AlignHCenter
                                    horizontalAlignment: Text.AlignHCenter
                                    text: "Conecta el cable USB y desbloquea la pantalla.\nLa detección se realiza automáticamente vía usbmuxd."
                                    color: uiTheme.textMuted
                                    font.family: uiTheme.family
                                    font.pixelSize: uiTheme.body
                                    lineHeight: 1.4
                                }
                            }
                        }

                        SectionGroup {
                            theme: uiTheme
                            visible: ctrl.connected
                            title: "Energía"
                            note: ctrl.battery_charging ? "Cargando" : "Batería"

                            RuledRow {
                                theme: uiTheme
                                label: "Nivel de carga"
                                showMeter: true
                                meterPercent: ctrl.battery_level
                                meterColor: ctrl.battery_charging ? uiTheme.positive : uiTheme.text
                                value: ctrl.battery_level + "%"
                                valueColor: uiTheme.text
                            }

                            RuledRow {
                                theme: uiTheme
                                label: "Salud real"
                                showMeter: ctrl.battery_health > 0
                                meterPercent: ctrl.battery_health
                                meterColor: uiTheme.healthColor(ctrl.battery_health)
                                value: ctrl.battery_health > 0 ? (ctrl.battery_health + "%") : "—"
                                valueColor: ctrl.battery_health > 0 ? uiTheme.healthColor(ctrl.battery_health) : uiTheme.textMuted
                            }

                            RuledRow {
                                theme: uiTheme
                                label: "Ciclos de carga"
                                value: ctrl.battery_cycles > 0 ? String(ctrl.battery_cycles) : "—"
                            }

                            RuledRow {
                                theme: uiTheme
                                label: "Capacidad real / diseño"
                                value: (ctrl.battery_max_mah > 0 && ctrl.battery_design_mah > 0)
                                       ? (ctrl.battery_max_mah + " / " + ctrl.battery_design_mah + " mAh")
                                       : "—"
                            }

                            RuledRow {
                                theme: uiTheme
                                label: "Temperatura y voltaje"
                                value: ctrl.battery_temp + " · " + ctrl.battery_voltage
                            }
                        }

                        SectionGroup {
                            theme: uiTheme
                            visible: ctrl.connected
                            title: "Almacenamiento"
                            note: ctrl.storage_total_gb > 0 ? (ctrl.storage_total_gb.toFixed(1) + " GB") : ""

                            RuledRow {
                                theme: uiTheme
                                label: "Espacio utilizado"
                                showMeter: ctrl.storage_total_gb > 0
                                meterPercent: ctrl.storage_used_ratio * 100
                                meterColor: ctrl.storage_used_ratio > 0.9 ? uiTheme.critical : (ctrl.storage_used_ratio > 0.8 ? uiTheme.warning : uiTheme.text)
                                value: ctrl.storage_total_gb > 0
                                       ? (ctrl.storage_used_gb.toFixed(1) + " GB (" + Math.round(ctrl.storage_used_ratio * 100) + "%)")
                                       : "—"
                            }

                            RuledRow {
                                theme: uiTheme
                                label: "Disponible"
                                value: ctrl.storage_total_gb > 0 ? (ctrl.storage_free_gb.toFixed(1) + " GB") : "—"
                            }
                        }

                        SectionGroup {
                            theme: uiTheme
                            visible: ctrl.connected
                            title: "Especificaciones"
                            note: ctrl.product_type !== "—" ? ctrl.product_type : ""

                            RuledRow {
                                theme: uiTheme
                                label: "Modelo"
                                value: ctrl.model_name
                            }

                            RuledRow {
                                theme: uiTheme
                                label: "Sistema"
                                value: "iOS " + ctrl.ios_version + (ctrl.build_version !== "—" ? (" (" + ctrl.build_version + ")") : "")
                            }

                            RuledRow {
                                theme: uiTheme
                                label: "Arquitectura y placa"
                                value: ctrl.cpu_arch + (ctrl.hardware_model !== "—" ? (" · " + ctrl.hardware_model) : "")
                            }

                            RuledRow {
                                theme: uiTheme
                                label: "Número de serie"
                                value: ctrl.serial_number
                                monospace: true
                                copyable: true
                                onCopyRequested: function(t) { root.copyToClipboard(t); }
                            }

                            RuledRow {
                                theme: uiTheme
                                label: "UDID"
                                value: ctrl.udid
                                monospace: true
                                copyable: true
                                onCopyRequested: function(t) { root.copyToClipboard(t); }
                            }
                        }

                        DeviceReport {
                            visible: root.deviceCtrl.connected && root.deviceCtrl.paired
                            theme: root.appTheme
                            ctrl: root.deviceCtrl
                            onCopyRequested: function(t) { root.copyToClipboard(t); }
                        }

                        MaintenanceSection {
                            theme: root.appTheme
                            ctrl: root.deviceCtrl
                        }
                    }

                    // ═══════════════ 1: PANTALLA USB (FASE 3) ═══════════════
                    ScreenPage {
                        id: screenPage
                        availableHeight: scrollView.height
                        fullScreenHost: fullScreenLayer
                        uiTheme: root.appTheme
                        ctrl: root.deviceCtrl
                        onCopyRequested: function(t) { root.copyToClipboard(t); }
                    }

                    // ═══════════════ 2: AIRDROP NATIVO (FASE 5) ═══════════════
                    AirDropPage {
                        id: airdropPage
                        uiTheme: root.appTheme
                        ctrl: root.deviceCtrl
                        onCopyRequested: function(t) { root.copyToClipboard(t); }
                    }

                    // ═══════════════ 2: APLICACIONES (IPAs) ═══════════════
                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: uiTheme.space6

                        RowLayout {
                            Layout.fillWidth: true
                            spacing: uiTheme.space4

                            ColumnLayout {
                                Layout.fillWidth: true
                                spacing: uiTheme.space1

                                Text {
                                    text: "Aplicaciones"
                                    color: uiTheme.text
                                    font.family: uiTheme.display
                                    font.pixelSize: uiTheme.page
                                    font.weight: Font.DemiBold
                                }

                                Text {
                                    Layout.fillWidth: true
                                    text: "Instala paquetes .ipa firmados en tu dispositivo por USB."
                                    color: uiTheme.textMuted
                                    font.family: uiTheme.family
                                    font.pixelSize: uiTheme.body
                                }
                            }

                            TextButton {
                                theme: uiTheme
                                Layout.alignment: Qt.AlignTop
                                primary: true
                                enabled: !ctrl.ipa_busy
                                text: ctrl.ipa_busy ? "Instalando..." : "Elegir .ipa"
                                onClicked: ipaDialog.open()
                            }
                        }

                        Rectangle {
                            Layout.fillWidth: true
                            implicitHeight: 132
                            radius: uiTheme.radiusMenu
                            color: dropArea.containsDrag ? uiTheme.surface : uiTheme.sidebar
                            border.color: dropArea.containsDrag ? uiTheme.outline : uiTheme.line
                            border.width: 1

                            Behavior on color { ColorAnimation { duration: uiTheme.fast } }
                            Behavior on border.color { ColorAnimation { duration: uiTheme.fast } }

                            DropArea {
                                id: dropArea
                                anchors.fill: parent
                                onDropped: function(drop) {
                                    if (drop.hasUrls && drop.urls.length > 0)
                                        ctrl.install_ipa(drop.urls[0].toString());
                                }
                            }

                            ColumnLayout {
                                anchors.centerIn: parent
                                spacing: uiTheme.space2

                                Image {
                                    Layout.alignment: Qt.AlignHCenter
                                    source: "qrc:/icons/download.svg"
                                    sourceSize.width: 20
                                    sourceSize.height: 20
                                    width: 20
                                    height: 20
                                    opacity: dropArea.containsDrag ? 1.0 : 0.6
                                }

                                Text {
                                    Layout.alignment: Qt.AlignHCenter
                                    text: ctrl.ipa_busy ? "Instalando paquete..." : "Suelta un archivo .ipa aquí"
                                    color: uiTheme.text
                                    font.family: uiTheme.family
                                    font.pixelSize: uiTheme.body
                                    font.weight: Font.DemiBold
                                }

                                Text {
                                    Layout.alignment: Qt.AlignHCenter
                                    text: ctrl.ipa_status
                                    color: uiTheme.textMuted
                                    font.family: uiTheme.family
                                    font.pixelSize: uiTheme.small
                                }
                            }
                        }

                        SectionGroup {
                            theme: uiTheme
                            title: "Motor de firma e instalación"

                            RuledRow {
                                theme: uiTheme
                                label: "xtool"
                                description: "Usa tu sesión Apple Developer ya configurada en el equipo"
                                value: ctrl.xtool_available ? ctrl.xtool_version : "No encontrado"
                                valueColor: ctrl.xtool_available ? uiTheme.positive : uiTheme.warning
                                monospace: true
                            }

                            RuledRow {
                                theme: uiTheme
                                label: "Dispositivo destino"
                                value: ctrl.connected ? (ctrl.device_name + " (" + ctrl.connection_type + ")") : "Ninguno conectado"
                            }
                        }

                        SectionGroup {
                            theme: uiTheme
                            title: "Registro reciente"

                            Rectangle {
                                Layout.fillWidth: true
                                implicitHeight: 190
                                radius: uiTheme.radiusControl
                                color: uiTheme.sidebar
                                border.color: uiTheme.line
                                border.width: 1

                                ScrollView {
                                    anchors.fill: parent
                                    anchors.margins: uiTheme.space3
                                    TextArea {
                                        readOnly: true
                                        selectByMouse: true
                                        text: ctrl.activity_log
                                        color: uiTheme.textMuted
                                        font.family: uiTheme.mono
                                        font.pixelSize: uiTheme.small
                                        wrapMode: TextEdit.Wrap
                                        background: null
                                    }
                                }
                            }
                        }
                    }

                    // ═══════════════ 3: ARCHIVOS & FOTOS (FASE 4A) ═══════════════
                    FilesPage {
                        uiTheme: root.appTheme
                        ctrl: root.deviceCtrl
                    }

                    // ═══════════════ 5: COPIAS DE SEGURIDAD (FASE 4B) ═══════════════
                    BackupsPage {
                        uiTheme: root.appTheme
                        ctrl: root.deviceCtrl
                        onCopyRequested: function(t) { root.copyToClipboard(t); }
                    }

                    // ═══════════════ 6: CUENTA APPLE / ICLOUD (FASE 6) ═══════════════
                    AccountPage {
                        uiTheme: root.appTheme
                        ctrl: root.deviceCtrl
                    }

                    // ═══════════════ 7: CONSOLA ═══════════════
                    ConsolePage {
                        uiTheme: root.appTheme
                        ctrl: root.deviceCtrl
                        availableHeight: scrollView.height
                    }

                    // ═══════════════ 8: EXTRA ═══════════════
                    ExtraPage {
                        id: extraPage
                        uiTheme: root.appTheme
                        ctrl: root.deviceCtrl
                        availableHeight: scrollView.height
                        onPageRequested: function(page) { root.currentPage = page; }
                        onSectionChanged: scrollView.contentY = 0
                    }
                }
            }
        }

        Rectangle {
            anchors.fill: parent
            z: 12
            visible: windowDrop.containsDrag
            color: "#e60e0e0f"

            Text {
                anchors.centerIn: parent
                text: "Suelta para enviar por AirDrop\nLas .ipa se instalan por USB"
                horizontalAlignment: Text.AlignHCenter
                lineHeight: 1.4
                color: uiTheme.text
                font.family: uiTheme.family
                font.pixelSize: uiTheme.title
            }
        }

        Column {
            z: 11
            anchors.right: parent.right
            anchors.bottom: parent.bottom
            anchors.margins: uiTheme.space4
            spacing: uiTheme.space3

            AirDropCard {
                uiTheme: root.appTheme
                ctrl: root.deviceCtrl
            }
            ReceivedPopup {
                uiTheme: root.appTheme
                ctrl: root.deviceCtrl
            }
        }

        Rectangle {
            id: fullScreenLayer
            anchors.fill: parent
            z: 10
            visible: screenPage.fullScreen
            color: "black"
            onVisibleChanged: if (visible) hint.opacity = 0.85

            Rectangle {
                id: hint
                z: 1
                anchors.top: parent.top
                anchors.topMargin: uiTheme.space4
                anchors.horizontalCenter: parent.horizontalCenter
                width: hintText.implicitWidth + 24
                height: 30
                radius: 15
                color: "#1b1b1d"
                opacity: 0
                visible: opacity > 0

                Behavior on opacity { NumberAnimation { duration: uiTheme.normal } }
                Timer {
                    running: hint.opacity === 0.85
                    interval: 2500
                    onTriggered: hint.opacity = 0
                }

                Text {
                    id: hintText
                    anchors.centerIn: parent
                    text: "Esc o F11 para salir"
                    color: uiTheme.text
                    font.family: uiTheme.family
                    font.pixelSize: uiTheme.small
                }
            }
        }
    }
}
