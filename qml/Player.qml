import QtQuick
import QtMultimedia
import QtCore
import Mosaic.Video
import Mosaic.Controls

// Full-screen player. A tap shows the controls (title, seek bar with times,
// back 10 s, play/pause, forward 10 s); they hide again after a few seconds
// of playback. Works in portrait and landscape.
Page {
    id: player
    property url source
    property string title
    property bool controls: true
    // O player é sempre escuro, como no telefone: os controles ficam
    // brancos nos dois temas.
    readonly property color ink: "#ffffff"

    function showControls() { controls = true; hide.restart() }
    function clock(ms) {
        const s = Math.max(0, Math.floor(ms / 1000))
        const h = Math.floor(s / 3600), m = Math.floor((s % 3600) / 60), sec = s % 60
        const two = n => (n < 10 ? "0" : "") + n
        return (h ? h + ":" + two(m) : m) + ":" + two(sec)
    }
    function seek(delta) { media.position = Math.max(0, Math.min(media.duration, media.position + delta)); showControls() }

    Rectangle { anchors.fill: parent; color: "black" }

    MediaPlayer {
        id: media
        source: player.source
        videoOutput: video
        audioOutput: AudioOutput {}
        Component.onCompleted: play()
        onPlaybackStateChanged: if (playbackState !== MediaPlayer.PlayingState) player.controls = true
    }

    VideoOutput {
        id: video
        anchors.fill: parent
        fillMode: VideoOutput.PreserveAspectFit
    }

    // Legendas ocultas (Configurações > Facilidade de acesso, shell.ini
    // captions, captions_size, captions_background): um .srt/.vtt ao lado do
    // vídeo, ou a primeira faixa de legendas do próprio vídeo.
    QtObject {
        id: captionPrefs
        property bool on: true
        property int size: 100
        property bool background: true
        function read() {
            const x = new XMLHttpRequest()
            try {
                x.open("GET", StandardPaths.writableLocation(StandardPaths.ConfigLocation) + "/mosaic/shell.ini", false)
                x.send()
            } catch (e) { return }
            const text = x.responseText || ""
            const value = (key, fallback) => { const m = new RegExp("^" + key + "=(.*)$", "m").exec(text); return m ? m[1].trim() : fallback }
            on = value("captions", "true") === "true"
            size = Math.max(100, Math.min(200, parseInt(value("captions_size", "100")) || 100))
            background = value("captions_background", "true") === "true"
        }
        Component.onCompleted: read()
    }
    Captions { id: captions }
    Connections {
        target: player
        function onSourceChanged() { captions.load(decodeURIComponent(String(player.source))) }
    }
    Component.onCompleted: captions.load(decodeURIComponent(String(player.source)))
    Binding {
        target: media
        property: "activeSubtitleTrack"
        value: captionPrefs.on && !captions.hasFile && media.subtitleTracks.length > 0 ? 0 : -1
    }

    Item {
        id: captionArea
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.bottom: parent.bottom
        anchors.bottomMargin: player.controls ? 150 : 40
        height: captionText.implicitHeight + 8
        visible: captionPrefs.on && captions.hasFile && captionText.text.length > 0
        Behavior on anchors.bottomMargin { NumberAnimation { duration: Theme.durationFast } }

        Rectangle {
            anchors.centerIn: captionText
            width: captionText.paintedWidth + 16
            height: captionText.paintedHeight + 6
            color: "#bf000000"
            visible: captionPrefs.background
        }
        Text {
            id: captionText
            anchors.horizontalCenter: parent.horizontalCenter
            width: parent.width - Theme.pageMargin * 2
            horizontalAlignment: Text.AlignHCenter
            wrapMode: Text.Wrap
            text: captions.hasFile ? captions.textAt(media.position) : ""
            color: "#ffffff"
            font.family: Theme.fontFamily
            font.pixelSize: Theme.fontNormal * captionPrefs.size / 100
            style: captionPrefs.background ? Text.Normal : Text.Outline
            styleColor: "#000000"
        }
    }

    TapHandler {
        onTapped: player.controls ? (player.controls = false) : player.showControls()
        onDoubleTapped: (e) => player.seek(e.position.x < player.width / 2 ? -10000 : 10000)
    }

    Timer {
        id: hide
        interval: 3500
        running: player.controls && media.playbackState === MediaPlayer.PlayingState
        onTriggered: player.controls = false
    }

    Item {
        anchors.fill: parent
        visible: opacity > 0
        opacity: player.controls ? 1 : 0
        Behavior on opacity { NumberAnimation { duration: Theme.durationFast } }

        Rectangle {
            anchors { left: parent.left; right: parent.right; top: parent.top }
            height: 72
            gradient: Gradient {
                GradientStop { position: 0; color: "#cc000000" }
                GradientStop { position: 1; color: "transparent" }
            }
        }
        Label {
            x: Theme.pageMargin
            y: Theme.margin * 2
            width: parent.width - Theme.pageMargin * 2
            text: player.title
            textStyle: "mediumLarge"
            color: player.ink
            wrapMode: Text.NoWrap
            elide: Text.ElideRight
        }

        Rectangle {
            id: bottom
            anchors { left: parent.left; right: parent.right; bottom: parent.bottom }
            height: buttons.height + seekBar.height + 48
            color: "#cc1f1f1f"

            Slider {
                id: seekBar
                anchors { left: parent.left; right: parent.right; top: parent.top; margins: Theme.pageMargin }
                anchors.topMargin: Theme.margin
                from: 0
                to: Math.max(1, media.duration)
                value: media.position
                // Marcador branco no trilho escuro: o player é escuro nos dois temas.
                thumbColor: player.ink
                trackColor: "#333333"
                onMoved: { media.position = value; player.showControls() }
            }
            Text {
                anchors.left: seekBar.left
                anchors.top: seekBar.bottom
                text: player.clock(media.position)
                color: player.ink
                font.family: Theme.fontFamily
                font.pixelSize: Theme.fontSmall
            }
            Text {
                anchors.right: seekBar.right
                anchors.top: seekBar.bottom
                text: player.clock(media.duration)
                color: "#99ffffff"
                font.family: Theme.fontFamily
                font.pixelSize: Theme.fontSmall
            }
            Row {
                id: buttons
                anchors.horizontalCenter: parent.horizontalCenter
                anchors.bottom: parent.bottom
                anchors.bottomMargin: Theme.margin * 1.5
                spacing: Theme.pageMargin * 1.5
                Repeater {
                    model: [
                        ["previous", () => player.seek(-10000)],
                        [media.playbackState === MediaPlayer.PlayingState ? "pause" : "play",
                         () => { media.playbackState === MediaPlayer.PlayingState ? media.pause() : media.play(); player.showControls() }],
                        ["next", () => player.seek(10000)],
                    ]
                    delegate: Tilt {
                        id: b
                        required property var modelData
                        required property int index
                        readonly property real size: index === 1 ? 64 : 48
                        width: size; height: size
                        onClicked: b.modelData[1]()
                        Rectangle {
                            anchors.fill: parent
                            radius: width / 2
                            color: b.pressed ? player.ink : "transparent"
                            border.color: player.ink
                            border.width: 2
                        }
                        Icon { anchors.centerIn: parent; name: b.modelData[0]; size: b.size * 0.45; color: b.pressed ? "#000000" : player.ink }
                    }
                }
            }
        }
    }

    Text {
        visible: media.error !== MediaPlayer.NoError
        anchors.centerIn: parent
        width: parent.width - Theme.pageMargin * 2
        horizontalAlignment: Text.AlignHCenter
        wrapMode: Text.Wrap
        text: "Não foi possível reproduzir este vídeo.\n" + media.errorString
        color: player.ink
        font.family: Theme.fontFamily
        font.pixelSize: Theme.fontNormal
    }

    Component.onDestruction: media.stop()
}
