use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::errors::Result;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NoteboxRegistryEntry {
    pub path: String,
    pub display_name: String,
    pub last_opened: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppConfig {
    pub notebox_path: Option<String>,
    #[serde(default)]
    pub notebox_registry: Vec<NoteboxRegistryEntry>,
}

impl AppConfig {
    /// Add or update a notebox in the registry. If one with the same canonical
    /// path exists, update its `last_opened` (`display_name` is set only when
    /// first added) and leave it where it is; otherwise add it at the end. The
    /// registry's order is the order noteboxes were added, which is the order
    /// the app lists them in.
    pub fn upsert_notebox(&mut self, path: &str, display_name: &str) {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        if let Some(entry) = self.notebox_registry.iter_mut().find(|e| e.path == path) {
            entry.last_opened = now;
        } else {
            self.notebox_registry.push(NoteboxRegistryEntry {
                path: path.to_string(),
                display_name: display_name.to_string(),
                last_opened: now,
            });
        }
    }

    /// Remove a notebox from the registry by path. Does not touch the filesystem.
    pub fn remove_notebox(&mut self, path: &str) {
        self.notebox_registry.retain(|e| e.path != path);
    }
}

fn config_path() -> PathBuf {
    crate::app_paths::config_dir().join("config.json")
}

/// Load the app config, removing registry entries whose notebox no longer
/// exists. If anything was removed (or `notebox_path` pointed nowhere), the
/// cleaned config is saved.
///
/// A notebox on an unmounted removable drive is removed too and must be picked
/// again later, which is better than keeping broken entries in the recent list.
pub fn load_config() -> AppConfig {
    let path = config_path();
    let mut cfg: AppConfig = std::fs::read_to_string(&path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();

    let registry_before = cfg.notebox_registry.len();
    cfg.notebox_registry
        .retain(|e| std::path::Path::new(&e.path).is_dir());
    let pruned_any = cfg.notebox_registry.len() != registry_before;

    let active_invalid = cfg
        .notebox_path
        .as_ref()
        .is_some_and(|p| !std::path::Path::new(p).is_dir());
    if active_invalid {
        cfg.notebox_path = None;
    }

    if pruned_any || active_invalid {
        if let Err(err) = save_config(&cfg) {
            log::warn!("config: failed to persist pruned registry: {err}");
        }
    }
    cfg
}

pub fn save_config(config: &AppConfig) -> Result<()> {
    let path = config_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let json = serde_json::to_string_pretty(config)?;
    std::fs::write(&path, json)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upsert_keeps_noteboxes_in_the_order_added() {
        let mut cfg = AppConfig::default();
        cfg.upsert_notebox("/notes/first", "First");
        cfg.upsert_notebox("/notes/second", "Second");
        cfg.upsert_notebox("/notes/third", "Third");
        // Opening an earlier notebox again must not move it.
        cfg.upsert_notebox("/notes/first", "First");

        let paths: Vec<&str> = cfg
            .notebox_registry
            .iter()
            .map(|e| e.path.as_str())
            .collect();
        assert_eq!(paths, ["/notes/first", "/notes/second", "/notes/third"]);
    }
}
