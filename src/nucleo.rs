//! Judo throw notebook core: throw selection by grade and focus, grip and
//! randori allocation, ukemi first, family coverage. No external crates.

#[derive(Clone, Copy, Debug)]
pub struct Input {
    pub grade: u32, // 1 beginner .. 6 advanced
    pub minutes: u32,
    pub focus: &'static str, // throws | grips | randori | groundwork
    pub partner_diff_kg: i32,
}

#[derive(Clone, Debug)]
pub struct Report {
    pub metrics: Vec<(String, String)>,
    pub rows: Vec<(String, String)>,
    pub hero_values: Vec<i64>,
    pub hero_labels: Vec<String>,
    pub notes: Vec<String>,
}

struct Throw {
    key: &'static str,
    family: &'static str, // te | ashi | koshi | sutemi
    min_grade: u32,
    difficulty: i64,
    mins: u32,
}

const THROWS: &[Throw] = &[
    Throw { key: "thr_deashi_barai", family: "ashi", min_grade: 1, difficulty: 3, mins: 5 },
    Throw { key: "thr_osoto_gari", family: "ashi", min_grade: 1, difficulty: 4, mins: 6 },
    Throw { key: "thr_ouchi_gari", family: "ashi", min_grade: 1, difficulty: 4, mins: 6 },
    Throw { key: "thr_kouchi_gari", family: "ashi", min_grade: 2, difficulty: 5, mins: 5 },
    Throw { key: "thr_okuri_ashi", family: "ashi", min_grade: 2, difficulty: 5, mins: 5 },
    Throw { key: "thr_sasae", family: "ashi", min_grade: 2, difficulty: 6, mins: 6 },
    Throw { key: "thr_ippon_seoi", family: "te", min_grade: 1, difficulty: 6, mins: 7 },
    Throw { key: "thr_morote_seoi", family: "te", min_grade: 2, difficulty: 6, mins: 7 },
    Throw { key: "thr_tai_otoshi", family: "te", min_grade: 2, difficulty: 6, mins: 7 },
    Throw { key: "thr_kata_guruma", family: "te", min_grade: 3, difficulty: 7, mins: 7 },
    Throw { key: "thr_uki_goshi", family: "koshi", min_grade: 1, difficulty: 4, mins: 6 },
    Throw { key: "thr_harai_goshi", family: "koshi", min_grade: 3, difficulty: 7, mins: 7 },
    Throw { key: "thr_uchi_mata", family: "ashi", min_grade: 3, difficulty: 8, mins: 8 },
    Throw { key: "thr_koshi_guruma", family: "koshi", min_grade: 2, difficulty: 6, mins: 6 },
    Throw { key: "thr_tomoe_nage", family: "sutemi", min_grade: 3, difficulty: 7, mins: 6 },
    Throw { key: "thr_sumi_gaeshi", family: "sutemi", min_grade: 4, difficulty: 8, mins: 6 },
    Throw { key: "thr_tani_otoshi", family: "sutemi", min_grade: 4, difficulty: 7, mins: 6 },
];

pub fn demo_input() -> Input {
    Input { grade: 3, minutes: 75, focus: "throws", partner_diff_kg: 8 }
}
pub fn extreme_input() -> Input {
    Input { grade: 99, minutes: 999, focus: "throws", partner_diff_kg: 999 }
}

pub fn analyze(inp: Input) -> Report {
    let grade = inp.grade.clamp(1, 6);
    let minutes = inp.minutes.clamp(25, 150);
    let focus = if ["throws", "grips", "randori", "groundwork"].contains(&inp.focus) {
        inp.focus
    } else {
        "throws"
    };
    let diff = inp.partner_diff_kg.clamp(-40, 40);

    let ukemi = (minutes / 6).clamp(5, 15);
    let grip_pct = if focus == "grips" { 25 } else { 10 };
    let grips = minutes * grip_pct / 100;
    let randori_pct = if focus == "randori" { 35 } else { 20 };
    let randori = minutes * randori_pct / 100;
    let ground = if focus == "groundwork" { minutes / 5 } else { 0 };
    let mut budget = minutes.saturating_sub(ukemi + grips + randori + ground + 3);

    let mut cands: Vec<(&Throw, i64)> = THROWS.iter()
        .filter(|t| t.min_grade <= grade)
        .map(|t| {
            let mut score = t.difficulty * 4 - (grade as i64 - t.min_grade as i64).abs() * 3;
            if diff.abs() >= 20 && t.family == "sutemi" {
                score -= 15; // sacrifice throws vs much heavier/lighter partner: care
            }
            if focus == "throws" {
                score += t.difficulty * 2;
            }
            (t, score)
        })
        .collect();
    cands.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.key.cmp(b.0.key)));

    let mut rows: Vec<(String, String)> = vec![
        ("blk_ukemi".into(), format!("{} min", ukemi)),
        ("blk_grip_fighting".into(), format!("{} min", grips)),
    ];
    let mut hero: Vec<i64> = vec![ukemi as i64, grips as i64];
    let mut labels: Vec<String> = vec!["blk_ukemi".into(), "blk_grip_fighting".into()];
    let mut families: Vec<&str> = Vec::new();
    let mut techniques = 0usize;
    // Cover throw families first, then fill by score.
    for family in ["te", "ashi", "koshi", "sutemi"] {
        if let Some((t, _)) = cands.iter().find(|(t, _)| t.family == family && t.mins <= budget) {
            rows.push((t.key.into(), format!("{} min", t.mins)));
            hero.push(t.difficulty * 2);
            labels.push(t.key.into());
            families.push(t.family);
            budget -= t.mins;
            techniques += 1;
        }
    }
    for (t, _) in &cands {
        if labels.iter().any(|l| l == t.key) || t.mins > budget {
            continue;
        }
        rows.push((t.key.into(), format!("{} min", t.mins)));
        hero.push(t.difficulty * 2);
        labels.push(t.key.into());
        if !families.contains(&t.family) {
            families.push(t.family);
        }
        budget -= t.mins;
        techniques += 1;
    }
    if ground > 0 {
        rows.push(("blk_osaekomi".into(), format!("{} min", ground / 2)));
        hero.push(ground as i64 / 2);
        labels.push("blk_osaekomi".into());
        rows.push(("blk_turnovers".into(), format!("{} min", ground - ground / 2)));
        hero.push((ground - ground / 2) as i64);
        labels.push("blk_turnovers".into());
    }
    rows.push(("blk_randori".into(), format!("{} min", randori)));
    hero.push(randori as i64);
    labels.push("blk_randori".into());
    rows.push(("blk_cooldown".into(), "3 min".into()));
    hero.push(3);
    labels.push("blk_cooldown".into());

    let rounds = (randori / 4).max(1);
    let mut notes = vec!["note_ukemi".to_string(), "note_tap".to_string(), "note_instructor".to_string()];
    if diff.abs() >= 20 {
        notes.push("note_partner".to_string());
    }
    if focus == "randori" {
        notes.push("note_randori".to_string());
    }
    Report {
        metrics: vec![
            ("techniques".into(), techniques.to_string()),
            ("randori_rounds".into(), rounds.to_string()),
            ("ukemi_minutes".into(), ukemi.to_string()),
            ("families".into(), format!("{}/4", families.len())),
        ],
        rows,
        hero_values: hero,
        hero_labels: labels,
        notes,
    }
}


fn num_after(text: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let i = text.find(&pat)? + pat.len();
    let rest = &text[i..];
    let colon = rest.find(':')?;
    let s = rest[colon + 1..].trim_start();
    let end = s.find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-')).unwrap_or(s.len());
    s[..end].parse::<f64>().ok()
}

fn str_after(text: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let i = text.find(&pat)? + pat.len();
    let rest = &text[i..];
    let colon = rest.find(':')?;
    let s = rest[colon + 1..].trim_start().strip_prefix('"')?;
    let end = s.find('"')?;
    Some(s[..end].to_string())
}

pub fn parse_input(text: &str) -> Input {
    let d = demo_input();
    let focus = match str_after(text, "focus").as_deref() {
        Some("throws") => "throws",
        Some("grips") => "grips",
        Some("randori") => "randori",
        Some("groundwork") => "groundwork",
        _ => d.focus,
    };
    Input {
        grade: num_after(text, "grade").map(|v| v as u32).unwrap_or(d.grade),
        minutes: num_after(text, "minutes").map(|v| v as u32).unwrap_or(d.minutes),
        focus,
        partner_diff_kg: num_after(text, "partner_diff_kg").map(|v| v as i32).unwrap_or(d.partner_diff_kg),
    }
}

fn kv_json(items: &[(String, String)]) -> String {
    items.iter().map(|(k, v)| format!("{{\"k\":\"{}\",\"v\":\"{}\"}}", k, v)).collect::<Vec<_>>().join(",")
}

pub fn report_json(r: &Report) -> String {
    let values: Vec<String> = r.hero_values.iter().map(|v| v.to_string()).collect();
    let labels: Vec<String> = r.hero_labels.iter().map(|l| format!("\"{}\"", l)).collect();
    let notes: Vec<String> = r.notes.iter().map(|l| format!("\"{}\"", l)).collect();
    format!(
        "{{\"metrics\":[{}],\"rows\":[{}],\"notes\":[{}],\"hero\":{{\"values\":[{}],\"labels\":[{}]}}}}",
        kv_json(&r.metrics), kv_json(&r.rows), notes.join(","), values.join(","), labels.join(","))
}
