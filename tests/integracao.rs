use ara1767::grafico::grafico_svg;
use ara1767::nucleo::{build, demo_input, demo_json, parse_input};
use ara1767::web::{health_json, PAGE};
#[test]
fn demo_numbers() {
    let r = build(demo_input());
    assert_eq!(r.weekly_min, 225.0);
    assert!((r.accuracy - 65.0).abs() < 0.01);
    assert_eq!(r.gap, 250.0);
    assert_eq!(r.tactics, 99.0);
    assert_eq!(r.recommendation, "tactics_first");
    assert!(demo_json().contains("\"weekly_min\""));
}
#[test]
fn split_sums_to_week_and_solved_clamped() {
    let r = build(parse_input("{\"puzzles_attempted\":10,\"puzzles_solved\":99}"));
    assert_eq!(r.accuracy, 100.0);
    assert!((r.tactics + r.openings + r.endgame + r.games - r.weekly_min).abs() < 0.01);
}
#[test]
fn grafico_deterministic_palette() {
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("#f87171"));
}
#[test]
fn i18n_and_readmes() {
    for needle in ["\"en\"", "\"pt\"", "\"es\"", "localStorage", "data-lang=\"pt\"", "ara1767-lang"] {
        assert!(PAGE.contains(needle), "missing {}", needle);
    }
    // same key count per language block (title..rec keys appear 3x each)
    assert_eq!(PAGE.matches("\"title\":").count(), 3);
    assert_eq!(PAGE.matches("\"rec_tactics_first\":").count(), 3);
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for other in ["README.md", "README.pt-BR.md", "README.es.md"] { assert!(txt.contains(other)); }
        assert!(txt.contains("assets/demo.gif"));
    }
    assert_eq!(health_json(), "{\"ok\":true,\"agente\":\"ara1767\",\"porta\":17670}");
}
