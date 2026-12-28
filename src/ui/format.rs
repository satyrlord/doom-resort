//! Player-facing names, numbers, and report stamps.

use doom_resort::scores::ScoreMap;

pub fn fmt_commas(n: u64) -> String {
    let s = n.to_string();
    let bytes = s.as_bytes();
    let mut out = String::with_capacity(s.len() + s.len() / 3);
    for (i, &b) in bytes.iter().enumerate() {
        if i > 0 && (bytes.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(b as char);
    }
    out
}

pub fn fmt_lei(n: u64) -> String {
    format!("{} LEI", fmt_commas(n))
}

pub fn fmt_time(secs: f32) -> String {
    let total = secs.max(0.0).round() as u32;
    format!("{}:{:02}", total / 60, total % 60)
}

pub fn mode_label(mode: ScoreMap) -> &'static str {
    match mode {
        ScoreMap::Map(map) => map.route().name,
        ScoreMap::ResortTour => "Resort Tour",
        ScoreMap::EndlessCarnival => "Endless Carnival",
    }
}

pub fn stamp_label(total_lei: u64) -> &'static str {
    if total_lei >= 40_000_000 {
        "PLAN DEPĂȘIT 420%!"
    } else if total_lei >= 20_000_000 {
        "CATASTROFĂ FESTIVĂ!"
    } else if total_lei >= 8_000_000 {
        "TOVARĂȘUL AVALANȘĂ!"
    } else if total_lei >= 2_500_000 {
        "AVIZ FAVORABIL!"
    } else {
        "ÎNCĂLZIRE DE SEZON"
    }
}
