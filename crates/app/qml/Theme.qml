import QtQuick

QtObject {
    // Palette — MacDots 2.0 neutral monochrome system
    readonly property color window: "#0e0e0f"
    readonly property color sidebar: "#141415"
    readonly property color raised: "#141415"
    readonly property color surface: "#1b1b1d"

    readonly property color line: "#14ffffff"
    readonly property color outline: "#40ffffff"
    readonly property color control: "#14ffffff"
    readonly property color hover: "#0fffffff"
    readonly property color pressed: "#21ffffff"
    readonly property color track: "#2effffff"

    readonly property color text: "#ededed"
    readonly property color textMuted: "#a1a1a6"
    readonly property color textFaint: "#7d7d82"
    readonly property color code: "#2c2c2e"

    readonly property color positive: "#46a758"
    readonly property color warning: "#f5a623"
    readonly property color critical: "#ff6166"
    readonly property color danger: "#c4373d"

    // Typography — two weights only: Font.Normal and Font.DemiBold
    readonly property string family: "Inter"
    readonly property string display: "Inter Display"
    readonly property string mono: "JetBrainsMono Nerd Font"
    readonly property int small: 12
    readonly property int body: 13
    readonly property int title: 15
    readonly property int page: 20
    readonly property var tabular: ({ "tnum": 1 })

    // Metrics
    readonly property int row: 44
    readonly property int controlHeight: 28
    readonly property int icon: 16
    readonly property int radiusControl: 6
    readonly property int radiusMenu: 10
    readonly property int radiusWindow: 12
    readonly property int space1: 4
    readonly property int space2: 8
    readonly property int space3: 12
    readonly property int space4: 16
    readonly property int space6: 24

    // Motion — OutQuint
    readonly property int fast: 130
    readonly property int normal: 220
    readonly property int pageSwitch: 320
    readonly property int glide: 360
    readonly property int easing: Easing.OutQuint

    function healthColor(pct) {
        if (pct <= 0)
            return text;
        if (pct < 75)
            return critical;
        if (pct < 85)
            return warning;
        return text;
    }
}
