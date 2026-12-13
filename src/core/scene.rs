use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Line {
    pub id: String,
    pub text: String,
    #[serde(default)]
    pub say: String,
    #[serde(default)]
    pub dur: f32,
}
impl Line {
    pub fn speech(&self) -> &str {
        if self.say.is_empty() {
            &self.text
        } else {
            &self.say
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Scene {
    pub name: String,
    pub t0: f32,
    pub t1: f32,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub tag: String,
    #[serde(default = "default_bg")]
    pub bg: String,
    #[serde(default)]
    pub line: Option<usize>,
    #[serde(default)]
    pub placement: usize,
}
fn default_bg() -> String {
    "#EFE4CB".into()
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Script {
    pub lines: Vec<Line>,
    pub scenes: Vec<Scene>,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cue {
    pub t0: f32,
    pub t1: f32,
    pub line: usize,
    pub part: usize,
}
fn split_sentences(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    for ch in s.chars() {
        cur.push(ch);
        if ch == '.' || ch == '!' || ch == '?' {
            let t = cur.trim().to_string();
            if !t.is_empty() {
                out.push(t);
            }
            cur.clear();
        }
    }
    let t = cur.trim().to_string();
    if !t.is_empty() {
        out.push(t);
    }
    out
}
impl Script {
    pub fn scene_at(&self, t: f32) -> Option<&Scene> {
        self.scenes
            .iter()
            .find(|s| t >= s.t0 && t < s.t1)
            .or_else(|| self.scenes.last())
    }
    pub fn srt_cues(&self) -> Vec<Cue> {
        let mut out = Vec::new();
        for (si, sc) in self.scenes.iter().enumerate() {
            let Some(li) = sc.line else { continue };
            let Some(line) = self.lines.get(li) else {
                continue;
            };
            if line.dur <= 0.0 {
                continue;
            }
            let parts = split_sentences(&line.text);
            if parts.is_empty() {
                continue;
            }
            let total_chars: usize = parts.iter().map(|p| p.chars().count()).sum();
            let start = sc.t0.max(0.0) + 0.10;
            let end = sc.t0 + line.dur + 0.30;
            let span = (end - start).max(0.2);
            let mut at = start;
            for (pi, p) in parts.iter().enumerate() {
                let share = (p.chars().count() as f32 / total_chars.max(1) as f32) * span;
                let t0 = at;
                let mut t1 = if pi == parts.len() - 1 {
                    end
                } else {
                    at + share
                };
                t1 = t1.min(sc.t1);
                if t1 > t0 {
                    out.push(Cue {
                        t0,
                        t1,
                        line: li,
                        part: pi,
                    });
                }
                at = t1;
            }
            let _ = si;
        }
        out.sort_by(|a, b| a.t0.partial_cmp(&b.t0).unwrap_or(std::cmp::Ordering::Equal));
        for i in 0..out.len().saturating_sub(1) {
            if out[i].t1 > out[i + 1].t0 - 0.04 {
                out[i].t1 = (out[i + 1].t0 - 0.04).max(out[i].t0 + 0.15);
            }
        }
        out
    }
    pub fn cue_at(&self, t: f32) -> Option<(Cue, &Line)> {
        self.srt_cues()
            .into_iter()
            .find(|c| t >= c.t0 && t < c.t1)
            .and_then(|c| self.lines.get(c.line).map(|l| (c, l)))
    }
    pub fn cue_text(&self, c: Cue) -> String {
        let Some(line) = self.lines.get(c.line) else {
            return String::new();
        };
        split_sentences(&line.text)
            .get(c.part)
            .cloned()
            .unwrap_or_default()
    }
    pub fn duration(&self) -> f32 {
        self.scenes.iter().map(|s| s.t1).fold(0.0, f32::max)
    }
    pub fn from_lines(lines: Vec<Line>, gap: f32) -> Self {
        let mut scenes = Vec::new();
        let mut at = 0.5f32;
        for (i, l) in lines.iter().enumerate() {
            let t0 = at;
            let t1 = t0 + l.dur.max(1.0) + gap;
            scenes.push(Scene {
                name: l.id.clone(),
                t0,
                t1,
                title: String::new(),
                tag: String::new(),
                bg: default_bg(),
                line: Some(i),
                placement: 0,
            });
            at = t1;
        }
        Script { lines, scenes }
    }
}
pub fn to_srt(script: &Script) -> String {
    fn ts(n: f32) -> String {
        let n = n.max(0.0);
        let h = (n / 3600.0) as u32;
        let m = ((n % 3600.0) / 60.0) as u32;
        let s = (n % 60.0) as u32;
        let ms = ((n - n.floor()) * 1000.0).round() as u32;
        format!("{h:02}:{m:02}:{s:02},{ms:03}")
    }
    let mut out = String::new();
    for (i, c) in script.srt_cues().iter().enumerate() {
        out.push_str(&format!(
            "{}\n{} --> {}\n{}\n\n",
            i + 1,
            ts(c.t0),
            ts(c.t1),
            script.cue_text(*c)
        ));
    }
    out
}
