import QtQuick
import QtQuick.Window
import Mosaic.Controls
import Mosaic.Video

Window {
    id: win
    width: 432
    height: 960
    visible: true
    visibility: Qt.platform.pluginName === "eglfs" ? Window.FullScreen : Window.Windowed
    color: Theme.background
    title: "Vídeos"

    VideoLibrary { id: library }

    PageStack {
        id: stack
        anchors.fill: parent
        Component.onCompleted: {
            // Opened with a file (e.g. from Photos): straight to the player;
            // Back then leaves the app.
            if (library.startFile) push(Qt.resolvedUrl("Player.qml"), { source: library.startFile, title: decodeURIComponent(library.startFile.split("/").pop()) })
            else push(Qt.resolvedUrl("Collection.qml"), { library: library })
        }
    }

    // Development: `--screenshots=<dir>`.
    Timer {
        readonly property string dir: {
            const a = Qt.application.arguments.find(s => s.startsWith("--screenshots="))
            return a ? a.split("=")[1] : ""
        }
        property int step: 0
        interval: 1500
        repeat: true
        running: dir.length > 0
        onTriggered: {
            const save = n => win.contentItem.grabToImage(r => r.saveToFile(dir + "/" + n + ".png"))
            const items = JSON.parse(library.itemsJson)
            const steps = [
                () => {}, () => {},
                () => save("collection"),
                () => { if (items.length) stack.push(Qt.resolvedUrl("Player.qml"), { source: "file://" + items[0].path, title: items[0].title }) },
                () => {}, () => {},
                () => { stack.currentItem.showControls() },
                () => save("player"),
                () => { stack.currentItem.controls = false },
                () => save("player-captions"),
            ]
            if (step < steps.length) steps[step]()
            else Qt.quit()
            step++
        }
    }
}
