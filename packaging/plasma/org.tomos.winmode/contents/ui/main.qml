pragma ComponentBehavior: Bound

import QtQuick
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
    property bool busy: false

    Plasma5Support.DataSource {
        id: runner
        engine: "executable"
        connectedSources: ["tomos-winmode status --json"]
        interval: 5000
        onNewData: (source, data) => {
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
            disconnectSource(source)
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
            color: root.vmState === "running" ? PlasmaCore.Theme.positiveBackgroundColor
                 : root.vmState === "paused" ? PlasmaCore.Theme.neutralBackgroundColor
                 : PlasmaCore.Theme.backgroundColor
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
        Text { text: "TomOS Windows Mode"; font.bold: true; color: PlasmaCore.Theme.textColor }
        Text { text: "Virtual machine: " + root.vmDomain; color: PlasmaCore.Theme.textColor }
        Text { text: "Status: " + root.vmState; color: PlasmaCore.Theme.textColor }
        Text { visible: root.errorText.length > 0; text: root.errorText; color: PlasmaCore.Theme.negativeTextColor; wrapMode: Text.Wrap }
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
