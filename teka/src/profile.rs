//! Session policy is selected before reading any user-controlled settings.
use crate::{config::{Config, NavPrefs}, pane::Loc};
use std::{path::Path, sync::OnceLock};

#[derive(Clone, Copy, Default)]
struct Mode {
    online: bool,
    persist: bool,
}

static MODE: OnceLock<Mode> = OnceLock::new();

pub fn init(args: &[String]) {
    let _ = MODE.set(Mode {
        online: args.iter().any(|a| a == "--online"),
        persist: args.iter().any(|a| a == "--persist"),
    });
}

fn mode() -> Mode {
    // Upstream unit tests exercise the persistence and remote adapters directly.
    MODE.get().copied().unwrap_or(Mode { online: cfg!(test), persist: cfg!(test) })
}

pub fn private() -> bool { !mode().persist }
pub fn local() -> bool { !mode().online }

pub fn title() -> &'static str {
    match (local(), private()) {
        (true, true) => "WindowsExplorerPersonal · Local · Privado",
        (true, false) => "WindowsExplorerPersonal · Local",
        (false, true) => "WindowsExplorerPersonal · Red · Privado",
        (false, false) => "WindowsExplorerPersonal · Red",
    }
}

pub fn pipe() -> &'static str {
    match (local(), private()) {
        (true, true) => "wep-local-private",
        (true, false) => "wep-local",
        (false, true) => "wep-online-private",
        (false, false) => "wep-online",
    }
}

pub const OFFLINE: &str = "Modo local. Para usar la red, abre WindowsExplorerPersonal con --online.";

pub fn require_network() -> Result<(), String> {
    if local() { Err(OFFLINE.into()) } else { Ok(()) }
}

fn local_path(path: &Path) -> bool {
    let s = path.to_string_lossy();
    if s.starts_with(['/', '\\']) && s[1..].starts_with(['/', '\\']) {
        return false;
    }
    !s.contains("://") && !crate::ftp::is_ftp(&s) && !crate::win::is_net_path(path)
}

pub fn allows(path: &Path) -> bool { !local() || local_path(path) }

pub fn blocked(loc: &Loc) -> bool {
    local() && match loc {
        Loc::Network(_) | Loc::Ftp(..) => true,
        Loc::Dir(p) | Loc::Archive(p, _) => !local_path(p),
        Loc::Search(spec, _) => spec.roots().any(|p| !local_path(p)),
        _ => false,
    }
}

pub fn restrict(nav: &mut NavPrefs) {
    if private() {
        nav.autostart = false;
        nav.background = false;
        nav.desktop_dbl = false;
        nav.label_ads = false;
        nav.backup_auto = false;
        nav.backup_dir.clear();
    }
    if local() {
        nav.events_on = false;
        nav.ext_decoders.clear();
        nav.index_roots.retain(|p| local_path(Path::new(p)));
        if !local_path(Path::new(&nav.backup_dir)) { nav.backup_dir.clear(); }
        if !local_path(Path::new(&nav.home_path)) { nav.home_path.clear(); nav.home = 0; }
    }
}

pub fn sanitize(mut cfg: Config) -> Config {
    restrict(&mut cfg.nav);
    cfg.welcomed = true;
    if local() {
        cfg.favorites.retain(|p| local_path(Path::new(p)));
        cfg.ftp_sites.clear();
        cfg.extra_windows.clear();
        cfg.nav.restore_windows = false;
        cfg.find_open = false;
        for pane in &mut cfg.tabs {
            for path in pane {
                if path.starts_with("network:") || !local_path(Path::new(path)) {
                    path.clear();
                }
            }
        }
    }
    cfg
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn local_paths_only() {
        for p in [r"\\example.invalid\data", "//example.invalid/share", "ftp://example.invalid", "sftp://example.invalid", "dav://example.invalid"] {
            assert!(!local_path(Path::new(p)));
        }
        assert!(local_path(&std::env::temp_dir()));
    }

    #[test]
    fn no_secret_in_settings_or_backup() {
        let mut cfg = Config::default();
        assert!(!cfg.nav.autostart && !cfg.nav.background);
        cfg.nav.cloud_gdrive_secret = "fake-secret".into();
        let data = serde_json::to_string(&cfg).unwrap();
        assert!(!data.contains("fake-secret") && !data.contains("cloud_gdrive_secret"));
        let old: Config = serde_json::from_str(r#"{"nav":{"cloud_gdrive_secret":"old"}}"#).unwrap();
        assert!(old.nav.cloud_gdrive_secret.is_empty());
    }
}
