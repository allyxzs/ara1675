use ara1675::{analyze, demo_items, grafico, helper, level, PAGINA};

#[test]
fn demo_analyze() {
    let s = analyze(&demo_items());
    assert_eq!(s.count, 6);
    assert!(s.total > 0.0 && !s.top.is_empty());
}
#[test]
fn empty() { assert_eq!(analyze(&[]).count, 0); }
#[test]
fn helper_value() { assert!((helper(10.0, 5.0) - 30.0).abs() < 0.001); }
#[test]
fn level_high() { assert_eq!(level(1e9), "high"); }
#[test]
fn grafico_deterministic() {
    assert_eq!(grafico(), grafico());
    assert!(grafico().contains("<svg"));
}
#[test]
fn trilingual_page() {
    for needle in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"", "localStorage", "ara1675-lang"] {
        assert!(PAGINA.contains(needle), "missing {}", needle);
    }
}
#[test]
fn readmes_linked() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let t = std::fs::read_to_string(f).unwrap();
        assert!(t.contains("README.pt-BR.md") && t.contains("README.es.md"), "{}", f);
    }
}
