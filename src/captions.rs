//! Legendas de um arquivo ao lado do vídeo: `filme.pt-BR.srt`, `filme.pt.srt`,
//! `filme.srt` ou o mesmo em `.vtt` (Configurações > Legendas ocultas decide
//! se aparecem e como).

use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq)]
pub struct Cue {
    pub start_ms: i64,
    pub end_ms: i64,
    pub text: String,
}

/// "00:01:02,500" ou "01:02.500" (WebVTT sem horas) em milissegundos.
pub fn parse_time(text: &str) -> Option<i64> {
    let text = text.trim().replace(',', ".");
    let (clock, millis) = text.split_once('.')?;
    let parts: Vec<i64> = clock.split(':').map(|p| p.parse().ok()).collect::<Option<_>>()?;
    let seconds = parts.iter().fold(0, |acc, p| acc * 60 + p);
    let millis: i64 = format!("{millis:0<3}")[..3].parse().ok()?;
    (parts.len() >= 2).then_some(seconds * 1000 + millis)
}

/// Sem marcações (<i>, {\an8}) que a tela não desenha.
fn strip_tags(line: &str) -> String {
    let mut out = String::new();
    let mut skipping: Option<char> = None;
    for c in line.chars() {
        match (skipping, c) {
            (None, '<') => skipping = Some('>'),
            (None, '{') => skipping = Some('}'),
            (Some(end), c) if c == end => skipping = None,
            (Some(_), _) => {}
            (None, c) => out.push(c),
        }
    }
    out.trim().to_string()
}

/// Lê SRT ou WebVTT: blocos separados por linha em branco, com a linha
/// "início --> fim" e o texto embaixo.
pub fn parse(text: &str) -> Vec<Cue> {
    let text = text.trim_start_matches('\u{feff}').replace("\r\n", "\n");
    text.split("\n\n")
        .filter_map(|block| {
            let mut lines = block.lines().skip_while(|l| !l.contains("-->"));
            let (start, end) = lines.next()?.split_once("-->")?;
            // WebVTT põe ajustes depois do fim ("00:05.000 align:start").
            let end = end.split_whitespace().next()?;
            let body: Vec<String> = lines.map(strip_tags).filter(|l| !l.is_empty()).collect();
            Some(Cue { start_ms: parse_time(start)?, end_ms: parse_time(end)?, text: body.join("\n") })
        })
        .filter(|c| !c.text.is_empty())
        .collect()
}

/// O texto na tela em `ms` ("" entre as falas).
pub fn text_at(cues: &[Cue], ms: i64) -> &str {
    cues.iter().find(|c| c.start_ms <= ms && ms < c.end_ms).map(|c| c.text.as_str()).unwrap_or("")
}

/// Onde procurar a legenda de `video`, o português primeiro.
pub fn sidecar_paths(video: &Path) -> Vec<PathBuf> {
    let stem = video.with_extension("");
    let stem = stem.display();
    ["pt-BR.srt", "pt.srt", "srt", "pt-BR.vtt", "pt.vtt", "vtt"].iter().map(|ext| PathBuf::from(format!("{stem}.{ext}"))).collect()
}

/// As legendas do primeiro arquivo que existir ao lado de `video`.
pub fn load_for(video: &Path) -> Vec<Cue> {
    sidecar_paths(video)
        .iter()
        .find_map(|p| std::fs::read(p).ok())
        .map(|bytes| parse(&String::from_utf8_lossy(&bytes)))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SRT: &str = "\u{feff}1\r\n00:00:01,000 --> 00:00:03,500\r\n<i>Olá!</i>\r\n\r\n2\r\n00:00:04,000 --> 00:00:06,000\r\nTudo bem?\r\nSim.\r\n";

    #[test]
    fn times_in_srt_and_vtt_forms() {
        assert_eq!(parse_time("00:01:02,500"), Some(62_500));
        assert_eq!(parse_time("01:02.5"), Some(62_500));
        assert_eq!(parse_time("1:00:00.000"), Some(3_600_000));
        assert_eq!(parse_time("abc"), None);
        assert_eq!(parse_time("12,000"), None);
    }

    #[test]
    fn srt_blocks_become_cues_without_tags() {
        let cues = parse(SRT);
        assert_eq!(cues.len(), 2);
        assert_eq!(cues[0], Cue { start_ms: 1000, end_ms: 3500, text: "Olá!".into() });
        assert_eq!(cues[1].text, "Tudo bem?\nSim.");
    }

    #[test]
    fn webvtt_with_settings_after_the_time() {
        let cues = parse("WEBVTT\n\n00:01.000 --> 00:02.000 align:start\n{\\an8}Em cima\n");
        assert_eq!(cues, vec![Cue { start_ms: 1000, end_ms: 2000, text: "Em cima".into() }]);
    }

    #[test]
    fn the_cue_on_screen_at_a_time() {
        let cues = parse(SRT);
        assert_eq!(text_at(&cues, 500), "");
        assert_eq!(text_at(&cues, 1000), "Olá!");
        assert_eq!(text_at(&cues, 3499), "Olá!");
        assert_eq!(text_at(&cues, 3500), "");
        assert_eq!(text_at(&cues, 5000), "Tudo bem?\nSim.");
    }

    #[test]
    fn portuguese_files_come_first() {
        let paths = sidecar_paths(Path::new("/v/filme.mp4"));
        assert_eq!(paths[0], PathBuf::from("/v/filme.pt-BR.srt"));
        assert_eq!(paths[2], PathBuf::from("/v/filme.srt"));
    }

    #[test]
    fn loads_the_file_next_to_the_video() {
        let dir = std::env::temp_dir().join(format!("mosaic-captions-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("filme.srt"), SRT).unwrap();
        assert_eq!(load_for(&dir.join("filme.mp4")).len(), 2);
        assert!(load_for(&dir.join("outro.mp4")).is_empty());
    }
}
