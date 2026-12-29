import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

// VEYARA OS Control Center (Phase 2 Qt/QML)
Rectangle {
    id: panel
    implicitWidth: 300
    implicitHeight: contentCol.implicitHeight + 32
    radius: Theme.radiusWindow
    color: Theme.surface
    border.color: Theme.border
    border.width: 1

    property string storeApiUrl: "http://127.0.0.1:7790"
    property string bridgeSummary: "Probing…"

    function refreshStatus() {
        const xhr = new XMLHttpRequest()
        xhr.open("GET", storeApiUrl + "/api/v1/health")
        xhr.onreadystatechange = function() {
            if (xhr.readyState !== XMLHttpRequest.DONE) return
            if (xhr.status === 200) {
                try {
                    const data = JSON.parse(xhr.responseText)
                    bridgeSummary = data.runtimes_available + "/" + data.runtimes_total + " runtimes ready"
                } catch (e) {
                    bridgeSummary = "Invalid API response"
                }
            } else {
                bridgeSummary = "Store API offline"
            }
        }
        xhr.send()
    }

    Component.onCompleted: refreshStatus()

    ColumnLayout {
        id: contentCol
        anchors.fill: parent
        anchors.margins: Theme.spaceMd
        spacing: Theme.spaceSm

        Text {
            text: "Control Center"
            color: Theme.textPrimary
            font.family: Theme.fontUi
            font.bold: true
            font.pixelSize: 14
        }

        GridLayout {
            Layout.fillWidth: true
            columns: 2
            columnSpacing: 8
            rowSpacing: 8

            Repeater {
                model: [
                    { title: "SELinux", sub: "Enforcing" },
                    { title: "Atomic Base", sub: "bootc / F45" },
                    { title: "VEYARA Bridge", sub: panel.bridgeSummary },
                    { title: "Audio", sub: "PipeWire" }
                ]
                delegate: Rectangle {
                    Layout.fillWidth: true
                    implicitHeight: 52
                    radius: Theme.radiusCard
                    color: Theme.surfaceElevated
                    border.color: Theme.border

                    ColumnLayout {
                        anchors.fill: parent
                        anchors.margins: 8
                        spacing: 2
                        Text {
                            text: modelData.title
                            color: Theme.textPrimary
                            font.family: Theme.fontUi
                            font.bold: true
                            font.pixelSize: 12
                        }
                        Text {
                            text: modelData.sub
                            color: Theme.textSecondary
                            font.family: Theme.fontMono
                            font.pixelSize: 10
                            elide: Text.ElideRight
                            Layout.fillWidth: true
                        }
                    }
                }
            }
        }

        RowLayout {
            Layout.fillWidth: true
            Text {
                text: Theme.darkMode ? "Theme: Dark" : "Theme: Light"
                color: Theme.textSecondary
                font.family: Theme.fontUi
                font.pixelSize: 12
                Layout.fillWidth: true
            }
            Button {
                text: Theme.darkMode ? "Switch to Light" : "Switch to Dark"
                onClicked: Theme.darkMode = !Theme.darkMode
            }
        }
    }
}
