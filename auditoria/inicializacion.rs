
// El flujo añade este test a una copia temporal, sin cambiar el árbol auditado.
#[test]
fn auditoria_inicio() {
    let cfg = config::Config::load();
    let original = std::env::var("AUDIT_PROFILE").unwrap() == "original";
    assert_eq!(cfg.nav.update_check, original);
    let ctx = eframe::CreationContext::_new_kittest(egui::Context::default());
    let _app = app::App::new(&ctx, cfg, vec![]);
    let active = update::state() != update::State::Idle;
    assert_eq!(active, original);
    std::fs::write("inicializado.txt", format!("update_active={active}")).unwrap();
    std::thread::sleep(std::time::Duration::from_secs(22));
    let end = match update::state() {
        update::State::Idle => "Idle",
        update::State::Checking => "Checking",
        update::State::Failed(_) => "Failed",
        _ => "Other",
    };
    std::fs::write("final.txt", end).unwrap();
    std::thread::sleep(std::time::Duration::from_secs(25));
}
