import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

// VEYARA OS Launcher (Phase 2 Qt/QML)
// Fetches live catalog metadata from local Rust veyara-store-api (127.0.0.1:7790).
Item {
    id: root
    implicitWidth: 580
    implicitHeight: 420

    property string storeApiUrl: "http://127.0.0.1:7790"
    property string selectedEcosystem: "all"
    property var catalogEntries: []
    property bool loading: false
    property string errorText: ""

    signal appSelected(string appId, string ecosystem)
    signal dismissRequested()

    function reloadCatalog() {
        loading = true
        errorText = ""
        const xhr = new XMLHttpRequest()
        const q = encodeURIComponent(searchField.text.trim())
        const eco = encodeURIComponent(selectedEcosystem)
        xhr.open("GET", storeApiUrl + "/api/v1/apps?ecosystem=" + eco + "&q=" + q)
        xhr.onreadystatechange = function() {
            if (xhr.readyState !== XMLHttpRequest.DONE) return
            loading = false
            if (xhr.status === 200) {
                try {
                    const parsed = JSON.parse(xhr.responseText)
                    catalogEntries = parsed.apps || []
                } catch (e) {
                    errorText = "Invalid JSON from veyara-store-api"
                }
            } else {
                errorText = "Store API unavailable (" + xhr.status + ")"
                catalogEntries = []
            }
        }
        xhr.send()
    }

    Component.onCompleted: reloadCatalog()
    Keys.onEscapePressed: root.dismissRequested()

    Rectangle {
        anchors.fill: parent
        radius: Theme.radiusWindow
        color: Theme.surface
        border.color: Theme.border
        border.width: 1

        ColumnLayout {
            anchors.fill: parent
            anchors.margins: Theme.spaceMd
            spacing: Theme.spaceSm

            TextField {
                id: searchField
                Layout.fillWidth: true
                placeholderText: "Search apps across Linux, Windows, Android, macOS…"
                color: Theme.textPrimary
                placeholderTextColor: Theme.textSecondary
                font.family: Theme.fontUi
                font.pixelSize: 13
                background: Rectangle {
                    radius: Theme.radiusControl
                    color: Theme.canvas
                    border.color: searchField.activeFocus ? Theme.accent : Theme.border
                }
                onTextChanged: searchTimer.restart()
            }

            Timer {
                id: searchTimer
                interval: 120
                onTriggered: root.reloadCatalog()
            }

            RowLayout {
                spacing: 6
                Repeater {
                    model: [
                        { id: "all", label: "All" },
                        { id: "linux", label: "Linux" },
                        { id: "windows", label: "Windows" },
                        { id: "android", label: "Android" },
                        { id: "macos", label: "macOS" }
                    ]
                    delegate: Button {
                        text: modelData.label
                        font.family: Theme.fontUi
                        font.pixelSize: 11
                        onClicked: {
                            root.selectedEcosystem = modelData.id
                            root.reloadCatalog()
                        }
                        background: Rectangle {
                            radius: 999
                            color: root.selectedEcosystem === modelData.id ? Theme.accent : Theme.surfaceElevated
                            border.color: root.selectedEcosystem === modelData.id ? Theme.accent : Theme.border
                        }
                        contentItem: Text {
                            text: parent.text
                            font: parent.font
                            color: root.selectedEcosystem === modelData.id ? Theme.accentText : Theme.textSecondary
                            horizontalAlignment: Text.AlignHCenter
                            verticalAlignment: Text.AlignVCenter
                        }
                    }
                }
            }

            Text {
                visible: root.errorText.length > 0
                text: root.errorText
                color: Theme.warning
                font.family: Theme.fontMono
                font.pixelSize: 11
            }

            ListView {
                Layout.fillWidth: true
                Layout.fillHeight: true
                clip: true
                spacing: 6
                model: root.catalogEntries

                delegate: Rectangle {
                    width: ListView.view.width
                    height: 56
                    radius: Theme.radiusCard
                    color: hoverArea.containsMouse ? Theme.surfaceHover : Theme.canvas
                    border.color: hoverArea.containsMouse ? Theme.accent : Theme.border

                    RowLayout {
                        anchors.fill: parent
                        anchors.margins: 10
                        ColumnLayout {
                            Layout.fillWidth: true
                            spacing: 2
                            Text {
                                text: modelData.app.name
                                color: Theme.textPrimary
                                font.family: Theme.fontUi
                                font.bold: true
                                font.pixelSize: 13
                            }
                            Text {
                                text: modelData.app.publisher + " · " + modelData.app.format
                                color: Theme.textSecondary
                                font.family: Theme.fontMono
                                font.pixelSize: 10
                            }
                        }
                        Rectangle {
                            radius: 4
                            color: Theme.surfaceElevated
                            border.color: Theme.border
                            implicitWidth: badgeLabel.implicitWidth + 14
                            implicitHeight: 22
                            Text {
                                id: badgeLabel
                                anchors.centerIn: parent
                                text: modelData.compatibility ? modelData.compatibility.status : "untested"
                                color: (modelData.compatibility && modelData.compatibility.status === "verified-working")
                                    ? Theme.success : Theme.textSecondary
                                font.family: Theme.fontMono
                                font.pixelSize: 10
                            }
                        }
                    }

                    MouseArea {
                        id: hoverArea
                        anchors.fill: parent
                        hoverEnabled: true
                        onClicked: root.appSelected(modelData.app.id, modelData.app.ecosystem)
                    }
                }
            }
        }
    }
}
