# mosaic-video

The Video app of **Mosaic**, a Linux phone shell with the look of Windows Phone 8.1 / 10 Mobile.

| Collection | Player |
|---|---|
| ![](docs/screenshots/collection.png) | ![](docs/screenshots/player.png) |

(Screenshots use generated demo clips, `MOSAIC_VIDEO_DEMO=1`. The video picture itself doesn't show in offscreen screenshots.)

## What it does

- **coleção**: videos under `~/Videos` (two folder levels deep, `XDG_VIDEOS_DIR` respected), newest first, each with a 16:9 frame, its length and date. Frames come from `ffmpeg` and lengths from `ffprobe` when they're installed (cached in `~/.cache/mosaic-video`); otherwise an icon.
- Full-screen player (QtMultimedia): tap to show or hide the controls — title, seek bar with elapsed and total time, back 10 s, play/pause, forward 10 s; double-tap the left or right half to jump 10 s. Controls hide after a few seconds of playback. Portrait and landscape.
- Captions (Configurações > Facilidade de acesso > Legendas ocultas: `captions`, `captions_size`, `captions_background` in `~/.config/mosaic/shell.ini`): a `.srt` or `.vtt` file next to the video (`filme.pt-BR.srt`, `filme.pt.srt` or `filme.srt` first), otherwise the video's own first subtitle track.
- `mosaic-video FILE` opens straight into the player (Photos uses this); Back then leaves the app.

Part of Mosaic — see [mosaic-shell](https://github.com/mateusseiboth/mosaic-shell), [mosaic-photos](https://github.com/mateusseiboth/mosaic-photos) and [mosaic-controls](https://github.com/mateusseiboth/mosaic-controls).

## Building

Needs Rust, Qt 6 (Base, Declarative, Multimedia) and [mosaic-controls](https://github.com/mateusseiboth/mosaic-controls) next to this repository:

```sh
git clone https://github.com/mateusseiboth/mosaic-controls
git clone https://github.com/mateusseiboth/mosaic-video
cd mosaic-video
cargo run                       # your ~/Videos
MOSAIC_VIDEO_DEMO=1 cargo run   # generated test clips (needs ffmpeg)
```

Install `target/release/mosaic-video` in `PATH` and `dist/org.mosaic.Video.desktop` in `/usr/share/applications`. Runtime: `qt6-multimedia` (Arch) with its FFmpeg backend; `ffmpeg` optional for thumbnails.

## Not affiliated with Microsoft

Independent project inspired by the Windows Phone design; not affiliated with or endorsed by Microsoft. Windows Phone is a trademark of Microsoft Corporation.

## License

GPL-3.0-or-later. See [LICENSE](LICENSE).
