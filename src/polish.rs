use crate::{model::*, store::Undo};
use eframe::egui::*;
use std::{collections::VecDeque, sync::mpsc::Receiver};
#[derive(Default)]
pub struct Extra {
    pub undo: Option<Undo>,
    pub closed: VecDeque<Page>,
    pub queue: VecDeque<Item>,
    pub theater: bool,
    pub pip: bool,
    pub skip_deadline: Option<std::time::Instant>,
    pub filter: String,
    pub updates: Option<Receiver<String>>,
    pub status: String,
    pub reset: bool,
    pub media: Option<crate::media::Session>,
    pub media_failed: bool,
    pub click: Option<std::time::Instant>,
    pub ambient: Option<TextureHandle>,
    pub ambient_time: f64,
}
pub fn chapters(desc: &str, len: f64) -> Vec<(f64, String)> {
    let mut out = Vec::new();
    for line in desc.lines().take(500) {
        let Some((code, label)) = line.trim().split_once(char::is_whitespace) else {
            continue;
        };
        let parts = code.trim_matches(['[', ']']).split(':').collect::<Vec<_>>();
        if !(2..=3).contains(&parts.len())
            || parts
                .iter()
                .any(|p| p.is_empty() || p.len() > 3 || !p.bytes().all(|x| x.is_ascii_digit()))
        {
            continue;
        }
        let mut t = 0.;
        for (n, p) in parts.iter().enumerate() {
            let v = p.parse::<u32>().unwrap();
            if n > 0 && v >= 60 {
                t = len;
                break;
            }
            t = t * 60. + v as f64;
        }
        let name = label.trim_start_matches([' ', '-', '–', '—']);
        if t < len && !name.is_empty() && out.last().is_none_or(|(s, _)| *s < t) {
            out.push((t, name.chars().take(90).collect()));
        }
    }
    out
}
#[test]
fn chapter_boundaries() {
    let c = chapters(
        "0:00 Intro\n00:18 - Demo\n0:99 Invalid\n0:12 Repeat\n1:01:02 End",
        4000.,
    );
    assert_eq!(
        c,
        vec![
            (0., "Intro".into()),
            (18., "Demo".into()),
            (3662., "End".into())
        ]
    );
}
pub fn latest() -> anyhow::Result<String> {
    let r: serde_json::Value =
        ureq::get("https://api.github.com/repos/Jisakai/Ember/releases/latest")
            .header("User-Agent", "Ember")
            .config()
            .timeout_global(Some(std::time::Duration::from_secs(10)))
            .build()
            .call()?
            .body_mut()
            .read_json()?;
    let version = |v: &str| {
        v.trim_start_matches('v')
            .split('.')
            .map(str::parse::<u32>)
            .collect::<Result<Vec<_>, _>>()
    };
    let tag = r["tag_name"].as_str().unwrap_or("?");
    Ok(if version(tag)? > version(env!("CARGO_PKG_VERSION"))? {
        format!("{tag} available")
    } else {
        "Up to date".into()
    })
}
