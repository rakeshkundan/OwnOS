import QtQuick
import QtQuick.Layouts

// VEYARA OS Floating Dock (Phase 2 Qt/QML)
Rectangle {
    id: dock
    radius: 14
    color: Qt.rgba(Theme.surface.r, Theme.surface.g, Theme.surface.b, 0.88)
    border.color: Theme.border
    border.width: 1
    implicitWidth: row.implicitWidth + 16
    implicitHeight: 56

    property string activeItemId: "bridge"
    property var items: [
        { id: "launcher", label: "Apps" },
        { id: "bridge",   label: "Bridge" },
        { id: "store",    label: "Store" },
        { id: "files",    label: "Files" },
        { id: "monitor",  label: "Monitor" },
        { id: "settings", label: "Settings" }
    ]

    signal itemActivated(string itemId)

    RowLayout {
        id: row
        anchors.centerIn: parent
        spacing: 6

        Repeater {
            model: dock.items
            delegate: Rectangle {
                width: 64
                height: 40
                radius: Theme.radiusControl
                color: area.containsMouse
                    ? Theme.surfaceHover
                    : (dock.activeItemId === modelData.id ? Theme.surfaceElevated : "transparent")
                border.color: dock.activeItemId === modelData.id ? Theme.accent : "transparent"

                Behavior on color { ColorAnimation { duration: Theme.motionStandardMs } }

                Text {
                    anchors.centerIn: parent
                    text: modelData.label
                    color: dock.activeItemId === modelData.id ? Theme.accent : Theme.textPrimary
                    font.family: Theme.fontUi
                    font.pixelSize: 12
                    font.weight: dock.activeItemId === modelData.id ? Font.DemiBold : Font.Normal
                }

                Rectangle {
                    visible: dock.activeItemId === modelData.id
                    width: 16
                    height: 2
                    radius: 1
                    color: Theme.accent
                    anchors.bottom: parent.bottom
                    anchors.bottomMargin: 3
                    anchors.horizontalCenter: parent.horizontalCenter
                }

                MouseArea {
                    id: area
                    anchors.fill: parent
                    hoverEnabled: true
                    onClicked: dock.itemActivated(modelData.id)
                }
            }
        }
    }
}
