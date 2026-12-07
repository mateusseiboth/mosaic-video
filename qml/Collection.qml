import QtQuick
import Mosaic.Controls

// "VÍDEOS" / "coleção": newest first, a 16:9 frame, the title, length and date.
Page {
    id: page
    property var library
    readonly property var items: library ? JSON.parse(library.itemsJson) : []

    function clock(s) {
        if (!s) return ""
        const h = Math.floor(s / 3600), m = Math.floor((s % 3600) / 60), sec = s % 60
        const two = n => (n < 10 ? "0" : "") + n
        return (h ? h + ":" + two(m) : m) + ":" + two(sec)
    }

    Rectangle { anchors.fill: parent; color: Theme.background }

    Pivot {
        id: pivot
        anchors.fill: parent
        anchors.topMargin: Theme.margin
        title: "Vídeos"

        PivotItem {
            header: "coleção"
            ListView {
                id: list
                anchors.fill: parent
                anchors.leftMargin: Theme.pageMargin
                anchors.rightMargin: Theme.pageMargin
                clip: true
                spacing: Theme.margin
                model: page.items
                delegate: Tilt {
                    id: row
                    required property var modelData
                    width: ListView.view.width
                    height: frame.height
                    onClicked: page.stack.push(Qt.resolvedUrl("Player.qml"), { source: "file://" + row.modelData.path, title: row.modelData.title })

                    Rectangle {
                        id: frame
                        width: 160
                        height: 90
                        color: Theme.accent
                        Image {
                            anchors.fill: parent
                            source: row.modelData.thumb
                            fillMode: Image.PreserveAspectCrop
                            asynchronous: true
                            sourceSize: Qt.size(320, 180)
                        }
                        Icon {
                            visible: !row.modelData.thumb
                            anchors.centerIn: parent
                            name: "video"
                            size: 32
                        }
                    }
                    Column {
                        anchors.left: frame.right
                        anchors.leftMargin: Theme.margin
                        anchors.right: parent.right
                        anchors.verticalCenter: frame.verticalCenter
                        Text {
                            width: parent.width
                            text: row.modelData.title
                            wrapMode: Text.Wrap
                            maximumLineCount: 2
                            elide: Text.ElideRight
                            color: Theme.foreground
                            font.family: Theme.fontFamily
                            font.pixelSize: Theme.fontMediumLarge
                        }
                        Text {
                            text: [page.clock(row.modelData.duration),
                                   new Date(row.modelData.time * 1000).toLocaleDateString(Qt.locale(), "d MMM yyyy")]
                                  .filter(s => s).join("  ·  ")
                            color: Theme.subtle
                            font.family: Theme.fontFamily
                            font.pixelSize: Theme.fontSmall
                        }
                    }
                }
            }
            Label {
                visible: page.items.length === 0
                x: Theme.pageMargin
                width: parent.width - Theme.pageMargin * 2
                text: "Nenhum vídeo. Os vídeos da pasta Vídeos aparecem aqui."
                textStyle: "subtle"
            }
        }
    }
}
