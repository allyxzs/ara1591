use ara1591::{analyze, demo_items, demo_text, grafico_svg, parse_items, PAGE};
use std::collections::BTreeSet;
#[test]
fn demo_score() {
    let s = analyze(demo_items());
    assert_eq!(s.score, 52); assert_eq!(s.done, 3);
    assert_eq!(s.flagged, 2); assert_eq!(s.overdue, 0);
    assert!(!s.insights.is_empty());
}
#[test]
fn empty_input() { let s = analyze(parse_items("{}")); assert_eq!(s.score, 0); assert_eq!(s.total, 0.0); }
#[test]
fn grafico_deterministic_and_matches_asset() {
    assert_eq!(grafico_svg(), grafico_svg());
    assert_eq!(std::fs::read_to_string("assets/grafico.svg").unwrap(), grafico_svg());
}
#[test]
fn demo_text_has_score() { assert!(demo_text().contains("score 52/100")); }
fn keys_of(lg: &str) -> BTreeSet<String> {
    let pat = format!("{}: {{", lg);
    let i = PAGE.find(&pat).unwrap_or_else(|| panic!("missing {}", lg));
    let rest = &PAGE[i..];
    let j = rest.find("}\n").unwrap_or_else(|| rest.find("},").unwrap());
    let block = &rest[..j];
    let mut out = BTreeSet::new();
    for part in block.split('"') {
        // keys appear as "key": — collect tokens followed by ':'
        let _ = part;
    }
    let bytes: Vec<char> = block.chars().collect();
    let mut k = 0;
    while k < bytes.len() {
        if bytes[k] == '"' {
            let mut m = k + 1;
            while m < bytes.len() && bytes[m] != '"' { m += 1; }
            if m + 1 < bytes.len() && bytes[m + 1] == ':' {
                out.insert(bytes[k + 1..m].iter().collect());
            }
            k = m;
        }
        k += 1;
    }
    out
}
#[test]
fn trilingual_page() {
    let en = keys_of("en");
    assert_eq!(keys_of("pt"), en);
    assert_eq!(keys_of("es"), en);
    for want in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"", "localStorage", "ara1591-lang"] {
        assert!(PAGE.contains(want), "missing {}", want);
    }
}
#[test]
fn readmes_link_each_other() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for link in ["README.md", "README.pt-BR.md", "README.es.md", "assets/demo.gif"] {
            assert!(txt.contains(link), "{} missing {}", f, link);
        }
    }
}
