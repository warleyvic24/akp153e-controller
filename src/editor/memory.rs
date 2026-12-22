//! O que o editor lembra entre aberturas e que não é configuração do aparelho: as ações usadas
//! por último (seção "Recentes" da biblioteca). Fica em `editor.json`, ao lado da config, e um
//! arquivo ilegível só faz o editor começar do zero.
use crate::config::schema::AppConfig;
use serde::{Deserialize, Serialize};

const FILE: &str = "editor.json";
/// Quantas ações recentes a biblioteca mostra.
pub(super) const MAX_RECENT: usize = 6;

#[derive(Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct Memory {
    /// Nome (em português, a chave do preset) das ações aplicadas, a mais nova primeiro.
    pub recent: Vec<String>,
}

impl Memory {
    fn path() -> Option<std::path::PathBuf> {
        AppConfig::path().map(|p| p.with_file_name(FILE))
    }

    pub fn open() -> Self {
        Self::path()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    /// Põe a ação no topo dos recentes (sem repetir) e grava.
    pub fn used(&mut self, preset: &str) {
        self.recent.retain(|r| r != preset);
        self.recent.insert(0, preset.to_string());
        self.recent.truncate(MAX_RECENT);
        self.save();
    }

    fn save(&self) {
        let Some(path) = Self::path() else { return };
        let Ok(json) = serde_json::to_string_pretty(self) else {
            return;
        };
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Err(e) = std::fs::write(&path, json) {
            log::warn!("memória do editor não gravada: {e}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recent_actions_go_to_the_top_without_repeating_and_stay_few() {
        let mut m = Memory::default();
        for p in ["A", "B", "C", "A", "D", "E", "F", "G"] {
            m.used(p);
        }
        assert_eq!(m.recent, ["G", "F", "E", "D", "A", "C"]);
    }
}
