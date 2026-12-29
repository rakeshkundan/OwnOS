pragma Singleton
import QtQuick

// VEYARA OS Design Tokens for Qt/QML (Phase 2)
// Mirrors desktop/themes/design-tokens.json — single source of truth.
QtObject {
    id: theme

    property bool darkMode: true

    readonly property color canvas:          darkMode ? "#0E1116" : "#F4F6F9"
    readonly property color surface:         darkMode ? "#151A22" : "#FFFFFF"
    readonly property color surfaceElevated: darkMode ? "#1C232E" : "#EDF1F6"
    readonly property color surfaceHover:    darkMode ? "#232C3A" : "#E2E8F0"
    readonly property color border:          darkMode ? "#283140" : "#D1D9E4"

    readonly property color textPrimary:     darkMode ? "#E6ECF5" : "#111827"
    readonly property color textSecondary:   darkMode ? "#8D99AD" : "#4B586E"
    readonly property color textDisabled:    darkMode ? "#586375" : "#8C98AA"

    readonly property color accent:          darkMode ? "#2EC4B6" : "#0D9488"
    readonly property color accentHover:     darkMode ? "#3DD5C7" : "#0F766E"
    readonly property color accentText:      darkMode ? "#071614" : "#FFFFFF"

    readonly property color warning:         darkMode ? "#E5A93C" : "#B47A14"
    readonly property color danger:          darkMode ? "#E05A5A" : "#C53A3A"
    readonly property color success:         darkMode ? "#38B880" : "#1C8A5C"

    readonly property string fontUi:   "Noto Sans"
    readonly property string fontMono: "JetBrains Mono"

    readonly property int radiusWindow:  12
    readonly property int radiusCard:    8
    readonly property int radiusControl: 6

    readonly property int spaceSm: 8
    readonly property int spaceMd: 16
    readonly property int spaceLg: 24

    readonly property int motionStandardMs: 180
}
