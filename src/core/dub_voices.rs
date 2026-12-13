use crate::dub::Runner;
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Voice {
    pub name: String,
    pub locale: String,
    pub gender: String,
}
pub fn bundled() -> Vec<Voice> {
    serde_json::from_str(include_str!("../../assets/edge-voices.json"))
        .expect("validated bundled voice catalog")
}
pub fn parse_cli(text: &str) -> Result<Vec<Voice>, String> {
    let mut voices = Vec::new();
    for line in text.lines() {
        let parts: Vec<_> = line.split_whitespace().collect();
        if parts.len() < 2 || !matches!(parts[1], "Male" | "Female") {
            continue;
        }
        let name = parts[0];
        let locale = name.split('-').take(2).collect::<Vec<_>>().join("-");
        let settings = crate::dub::Settings {
            voice: name.into(),
            ..Default::default()
        };
        settings.validate()?;
        voices.push(Voice {
            name: name.into(),
            locale,
            gender: parts[1].into(),
        });
    }
    voices.sort_by(|a, b| a.name.cmp(&b.name));
    voices.dedup_by(|a, b| a.name == b.name);
    if voices.is_empty() {
        Err("Katalog Edge TTS kosong / format tidak dikenal".into())
    } else {
        Ok(voices)
    }
}
pub fn matching<'a>(voices: &'a [Voice], locale: &str, query: &str) -> Vec<&'a Voice> {
    let query = query.trim().to_lowercase();
    voices
        .iter()
        .filter(|v| {
            (locale.is_empty() || v.locale == locale)
                && (query.is_empty()
                    || format!("{} {} {}", v.name, v.locale, v.gender)
                        .to_lowercase()
                        .contains(&query))
        })
        .collect()
}
pub fn refresh() -> Result<Vec<Voice>, String> {
    Runner::discover()?.voices()
}
