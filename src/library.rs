//! Video collection: files under ~/Videos with a thumbnail (a frame taken
//! with ffmpeg when it is installed) and their length (ffprobe).

use std::collections::hash_map::DefaultHasher;
use std::fs;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use serde::Serialize;

const VIDEO_EXT: &[&str] = &["mp4", "mkv", "webm", "mov", "avi", "3gp", "m4v", "ogv"];

#[derive(Debug, Clone, Serialize)]
pub struct Video {
    pub path: String,
    pub title: String,
    pub time: i64,
    /// Seconds, 0 when unknown.
    pub duration: i64,
    /// `file://` URL, empty until made (or when ffmpeg is missing).
    pub thumb: String,
}

pub fn demo() -> bool {
    std::env::var("MOSAIC_VIDEO_DEMO").as_deref() == Ok("1")
}

fn home() -> PathBuf {
    PathBuf::from(std::env::var("HOME").unwrap_or_default())
}

fn cache_dir() -> PathBuf {
    std::env::var("XDG_CACHE_HOME").map(PathBuf::from).unwrap_or_else(|_| home().join(".cache")).join("mosaic-video")
}

/// ~/Videos (from user-dirs if set), or the generated demo folder.
pub fn root() -> PathBuf {
    if demo() {
        return cache_dir().join("demo");
    }
    let cfg = std::env::var("XDG_CONFIG_HOME").map(PathBuf::from).unwrap_or_else(|_| home().join(".config"));
    for line in fs::read_to_string(cfg.join("user-dirs.dirs")).unwrap_or_default().lines() {
        if let Some(v) = line.strip_prefix("XDG_VIDEOS_DIR=") {
            return PathBuf::from(v.trim_matches('"').replace("$HOME", &home().to_string_lossy()));
        }
    }
    home().join("Videos")
}

fn thumb_path(path: &str, time: i64) -> PathBuf {
    let mut h = DefaultHasher::new();
    path.hash(&mut h);
    time.hash(&mut h);
    cache_dir().join(format!("{:016x}.png", h.finish()))
}

/// "Viagem_praia-2026" -> "Viagem praia 2026"
fn title_of(p: &Path) -> String {
    p.file_stem().map(|s| s.to_string_lossy().replace(['_', '-', '.'], " ")).unwrap_or_default()
}

pub fn scan() -> Vec<Video> {
    let mut out = Vec::new();
    let mut dirs = vec![(root(), 0)];
    while let Some((dir, depth)) = dirs.pop() {
        let Ok(entries) = fs::read_dir(&dir) else { continue };
        for e in entries.flatten() {
            let p = e.path();
            if e.file_name().to_string_lossy().starts_with('.') {
                continue;
            }
            if p.is_dir() {
                if depth < 2 {
                    dirs.push((p, depth + 1));
                }
                continue;
            }
            let ext = p.extension().map(|x| x.to_string_lossy().to_lowercase()).unwrap_or_default();
            if !VIDEO_EXT.contains(&ext.as_str()) {
                continue;
            }
            let time = e.metadata().and_then(|m| m.modified()).ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map(|d| d.as_secs() as i64).unwrap_or(0);
            let path = p.to_string_lossy().into_owned();
            let thumb = thumb_path(&path, time);
            out.push(Video {
                title: title_of(&p),
                thumb: if thumb.exists() { format!("file://{}", thumb.display()) } else { String::new() },
                duration: 0,
                path,
                time,
            });
        }
    }
    out.sort_by(|a, b| b.time.cmp(&a.time));
    out
}

/// Length in seconds via ffprobe, if installed.
pub fn duration(path: &str) -> i64 {
    std::process::Command::new("ffprobe")
        .args(["-v", "error", "-show_entries", "format=duration", "-of", "default=nw=1:nk=1", path])
        .output()
        .ok()
        .and_then(|o| String::from_utf8_lossy(&o.stdout).trim().parse::<f64>().ok())
        .map(|d| d.round() as i64)
        .unwrap_or(0)
}

/// A frame two seconds in (or the first one for short clips).
pub fn make_thumb(v: &Video) -> Option<String> {
    let out = thumb_path(&v.path, v.time);
    if !out.exists() {
        fs::create_dir_all(cache_dir()).ok()?;
        let grab = |at: &str| {
            std::process::Command::new("ffmpeg")
                .args(["-loglevel", "error", "-y", "-ss", at, "-i", &v.path, "-frames:v", "1", "-vf", "scale=480:-1"])
                .arg(&out)
                .status()
                .map(|s| s.success())
                .unwrap_or(false)
        };
        if !(grab("2") && out.exists()) && !grab("0") {
            return None;
        }
    }
    out.exists().then(|| format!("file://{}", out.display()))
}

/// Demo clips: short ffmpeg test patterns (when ffmpeg exists).
pub fn make_demo() {
    let root = root();
    // A subtitle for the first clip (Configurações > Legendas ocultas).
    let subtitle = root.join("Férias na praia.srt");
    if !subtitle.exists() {
        let _ = fs::create_dir_all(&root);
        let _ = fs::write(&subtitle, "1\n00:00:00,000 --> 00:00:12,000\nQue dia lindo na praia!\n");
    }
    if root.join(".made").exists() {
        return;
    }
    let _ = fs::create_dir_all(&root);
    let clips = [
        ("Férias na praia", "testsrc2", 12, 0),
        ("Aniversário da Ana", "smptebars", 8, 86400),
        ("Show no parque", "mandelbrot", 10, 86400 * 9),
        ("Primeiros passos", "rgbtestsrc", 6, 86400 * 30),
    ];
    let now = std::time::SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
    for (title, src, secs, ago) in clips {
        let path = root.join(format!("{title}.mp4"));
        let _ = std::process::Command::new("ffmpeg")
            .args(["-loglevel", "error", "-y", "-f", "lavfi", "-i", &format!("{src}=size=640x360:rate=24"),
                   "-t", &secs.to_string(), "-pix_fmt", "yuv420p"])
            .arg(&path)
            .status();
        let _ = std::process::Command::new("touch").arg("-d").arg(format!("@{}", now - ago)).arg(&path).status();
    }
    let _ = fs::write(root.join(".made"), "");
}
