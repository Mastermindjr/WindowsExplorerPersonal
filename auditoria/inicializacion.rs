#[test]
fn auditoria_inicio() {
    let private = std::env::var("AUDIT_PROFILE").unwrap() == "privado";
    let args = if private { vec![] } else { vec!["--persist".to_owned()] };
    profile::init(&args);
    assert_eq!(profile::private(), private);
    assert!(profile::local() && profile::require_network().is_err());
    let cfg = config::Config::load();
    assert!(!cfg.nav.autostart && !cfg.nav.background);
    assert!(cfg.tabs.iter().flatten().all(|s| s.is_empty()));
    assert!(network::list(None).is_err());
    assert!(!profile::allows(std::path::Path::new(r"\\example.invalid\data")));
    network::prefetch();
    cfg.save();
    assert_eq!(config::path().exists(), !private);
    if private {
        crashlog::record("registro sintético");
        assert!(!crashlog::path().exists());
    }
    let ctx = eframe::CreationContext::_new_kittest(egui::Context::default());
    let _app = app::App::new(&ctx, cfg, vec![]);
    std::fs::write("inicializado.txt", profile::title()).unwrap();
    std::thread::sleep(std::time::Duration::from_secs(22));
    std::fs::write("final.txt", "OK").unwrap();
    std::thread::sleep(std::time::Duration::from_secs(25));
}
