pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import org.kde.plasma.plasmoid
import org.kde.plasma.plasma5support as Plasma5Support
import org.kde.plasma.core as PlasmaCore

PlasmoidItem {
    id: root
    Plasmoid.title: "TomOS Windows Mode"
    Plasmoid.icon: "windows"
    preferredRepresentation: compactRepresentation

    property string vmState: "unknown"
    property string vmDomain: "tomos-windows"
    property string errorText: ""

    Plasma5Support.DataSource {
        id: runner
        engine: "executable"
        connectedSources: ["tomos-winmode status --json"]
        interval: 5000
        onNewData: (source, data) => {
            if (source === "tomos-winmode status --json") {
                if (data["exit code"] === 0) {
                    try {
                        const result = JSON.parse(data.stdout)
                        root.vmState = result.state || "unknown"
                        root.vmDomain = result.domain || "tomos-windows"
                        root.errorText = ""
                    } catch (e) {
                        root.errorText = "Invalid status response"
                    }
                } else {
                    root.vmState = "unavailable"
                    root.errorText = data.stderr || "tomos-winmode is unavailable"
                }
            } else {
                disconnectSource(source)
            }
        }
    }

    function runAction(action) {
        runner.connectSource("tomos-winmode " + action)
    }

    compactRepresentation: Item {
        Layout.minimumWidth: chip.implicitWidth + 12
        Layout.minimumHeight: chip.implicitHeight + 8
        Rectangle {
            id: chip
            anchors.centerIn: parent
            radius: height / 2
            height: 30
            width: label.implicitWidth + 22
            color: PlasmaCore.Theme.backgroundColor
            border.color: root.vmState === "running" ? PlasmaCore.Theme.positiveTextColor : PlasmaCore.Theme.textColor
            Text {
                id: label
                anchors.centerIn: parent
                text: root.vmState === "running" ? "Windows · On"
                    : root.vmState === "paused" ? "Windows · Paused"
                    : root.vmState === "saved" ? "Windows · Saved"
                    : root.vmState === "unavailable" ? "Windows · Error" : "Windows · Off"
                color: PlasmaCore.Theme.textColor
            }
        }
        MouseArea {
            anchors.fill: parent
            onClicked: root.expanded = !root.expanded
        }
    }

    fullRepresentation: ColumnLayout {
        spacing: 8
        Label { text: "TomOS Windows Mode"; font.bold: true }
        Label { text: "Virtual machine: " + root.vmDomain }
        Label { text: "Status: " + root.vmState }
        Label { visible: root.errorText.length > 0; text: root.errorText; wrapMode: Text.Wrap }
        RowLayout {
            Button { text: "Start"; enabled: root.vmState !== "running"; onClicked: root.runAction("start") }
            Button { text: "Pause"; enabled: root.vmState === "running"; onClicked: root.runAction("pause") }
            Button { text: "Resume"; enabled: root.vmState === "paused"; onClicked: root.runAction("resume") }
        }
        RowLayout {
            Button { text: "Save"; enabled: root.vmState === "running" || root.vmState === "paused"; onClicked: root.runAction("save") }
            Button { text: "Shut down"; enabled: root.vmState === "running" || root.vmState === "paused"; onClicked: root.runAction("shutdown") }
        }
    }
}
