use ara1759::grafico::grafico_svg;
use ara1759::nucleo::{analyze, demo_input, extreme_input, parse_input, Input};
use ara1759::web::{health_json, route, PAGE};

#[test]
fn demo_deterministic_and_shaped() {
    let a = analyze(demo_input());
    let b = analyze(demo_input());
    assert_eq!(a.metrics, b.metrics);
    assert_eq!(a.rows, b.rows);
    assert_eq!(a.metrics.len(), 4);
    assert!(!a.rows.is_empty());
    assert_eq!(a.hero_values.len(), a.rows.len());
    assert!(!a.notes.is_empty());
}

#[test]
fn extreme_clamped_and_parse() {
    let r = analyze(extreme_input());
    assert!(!r.rows.is_empty());
    assert!(r.hero_values.iter().all(|v| *v >= 0));
    let parsed = parse_input(r#"{"grade":3,"minutes":60,"focus":"grips","partner_diff_kg":-10}"#);
    assert_eq!(parsed.grade, 3);
    assert_eq!(parsed.focus, "grips");
    assert_eq!(parsed.partner_diff_kg, -10);
}

#[test]
fn grafico_deterministic() {
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("#facc15"));
}

#[test]
fn routes_health_demo_post() {
    assert_eq!(health_json(), "{\"ok\":true,\"agente\":\"ara1759\",\"porta\":17590}");
    let (status, _, body) = route("GET", "/api/demo", "");
    assert_eq!(status, 200);
    assert!(body.contains("\"metrics\""));
    let (status, _, body) = route("POST", "/api/plan", r#"{"grade": 3, "minutes": 75, "focus": "throws", "partner_diff_kg": 8}"#);
    assert_eq!(status, 200);
    assert!(body.contains("\"rows\""));
    let (status, _, _) = route("GET", "/nope", "");
    assert_eq!(status, 404);
}

fn i18n_keys(lang: &str) -> Vec<String> {
    let start = PAGE.find("const I18N = ").unwrap() + "const I18N = ".len();
    let end = PAGE[start..].find(";\n").unwrap() + start;
    let json = &PAGE[start..end];
    let marker = format!("\"{}\": {{", lang);
    let s = json.find(&marker).unwrap() + marker.len();
    let rest = &json[s..];
    // Keys are the quoted strings followed by ": " at this object level;
    // values in this dictionary never contain that pattern.
    let mut keys = Vec::new();
    let bytes: Vec<char> = rest.chars().collect();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == '"' {
            let mut j = i + 1;
            let mut word = String::new();
            while j < bytes.len() && bytes[j] != '"' {
                word.push(bytes[j]);
                j += 1;
            }
            if j + 1 < bytes.len() && bytes[j + 1] == ':' {
                keys.push(word);
            }
            i = j + 1;
            if keys.len() > 0 && rest[..rest.char_indices().nth(i).map(|(b, _)| b).unwrap_or(rest.len())].ends_with("}, \"") {
                break;
            }
        } else if bytes[i] == '}' && i > 0 {
            break;
        } else {
            i += 1;
        }
    }
    keys.sort();
    keys
}

#[test]
fn trilingual_ui_and_readmes() {
    let en = i18n_keys("en");
    assert!(en.len() >= 30, "en keys {}", en.len());
    assert_eq!(i18n_keys("pt"), en);
    assert_eq!(i18n_keys("es"), en);
    for needle in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"", "localStorage", "#facc15"] {
        assert!(PAGE.contains(needle), "page missing {}", needle);
    }
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let text = std::fs::read_to_string(f).unwrap_or_else(|e| panic!("{}: {}", f, e));
        assert!(text.contains("README.pt-BR.md") && text.contains("README.es.md"), "{}", f);
    }
}

#[test]
fn ukemi_first_and_families_covered() {
    let r = analyze(demo_input());
    assert_eq!(r.rows[0].0, "blk_ukemi");
    assert_eq!(r.rows.last().unwrap().0, "blk_cooldown");
    let fams = r.metrics.iter().find(|(k, _)| k == "families").unwrap();
    assert!(fams.1.ends_with("/4"));
    let heavy = analyze(Input { grade: 6, minutes: 90, focus: "throws", partner_diff_kg: 35 });
    assert!(heavy.notes.iter().any(|n| n == "note_partner"));
}

