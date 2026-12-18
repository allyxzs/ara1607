use ara1607::{compute, demo_input, grafico_svg, parse_input, Input, PAGINA};
#[test] fn demo_carnot() {
    let r = compute(demo_input()).unwrap();
    assert!((r.carnot_efficiency_pct - 50.0).abs() < 0.001);
    assert!((r.max_work_j + r.heat_rejected_j - 1000.0).abs() < 0.01);
    assert!(r.heat_pump_cop > r.fridge_cop);
}
#[test] fn invalid_temperatures() {
    assert!(compute(Input { hot_k: 300.0, cold_k: 300.0, heat_in_j: 10.0 }).is_err());
    assert!(compute(Input { hot_k: 0.0, cold_k: 10.0, heat_in_j: 10.0 }).is_err());
}
#[test] fn parse_example() {
    let i = parse_input("{\"hot_k\": 600, \"cold_k\": 300, \"heat_in_j\": 1000}");
    assert_eq!(i.hot_k, 600.0); assert_eq!(i.cold_k, 300.0);
}
#[test] fn grafico_deterministic_and_file() {
    assert_eq!(grafico_svg(), grafico_svg());
    let f = std::fs::read_to_string("assets/grafico.svg").unwrap();
    assert_eq!(f, grafico_svg());
}
#[test] fn trilingual_page() {
    for tok in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"", "localStorage", "f_hot_k", "r_carnot_efficiency_pct"] {
        assert!(PAGINA.contains(tok), "missing {}", tok);
    }
    assert_eq!(PAGINA.matches("\"f_hot_k\":").count(), 3);
    assert_eq!(PAGINA.matches("\"r_max_work_j\":").count(), 3);
}
#[test] fn readmes_and_assets() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let t = std::fs::read_to_string(f).unwrap();
        for link in ["README.md", "README.pt-BR.md", "README.es.md", "assets/demo.gif"] {
            assert!(t.contains(link), "{} missing {}", f, link);
        }
    }
    for f in ["assets/logo.svg", "assets/print.png", "assets/demo.gif", "assets/grafico.svg"] {
        assert!(std::fs::metadata(f).unwrap().len() > 100, "{}", f);
    }
}
