//! Ações prontas do Omarchy (Arch + Hyprland), só oferecidas onde ele está instalado. São comandos
//! comuns ("Comando"): dá para abrir a tecla e mudar o número da área ou a opção.
use super::{Preset, APPS, DEVICE, KEYS, MEDIA, NAV};
use crate::config::schema::ButtonAction;

pub(super) const CATEGORY: &str = "Omarchy";

/// Grava ou para: o mesmo par de comandos do atalho Alt+Print do Omarchy.
const RECORD_SCREEN: &str = "omarchy capture screenrecording --stop-recording || omarchy menu toggle trigger.capture.screenrecord";

/// Nome, ícone, cor e comando de cada ação, na ordem da biblioteca.
#[rustfmt::skip]
const ACTIONS: [(&str, &str, [u8; 3], &str); 20] = [
    ("Menu do Omarchy", "lucide:menu", APPS, "omarchy menu toggle root"),
    ("Terminal", "lucide:terminal", APPS, "omarchy launch terminal"),
    ("Navegador", "globe", APPS, "omarchy launch browser"),
    ("Arquivos", "folder", APPS, "omarchy launch files"),
    ("Área 1", "lucide:layout-grid", NAV, "hyprctl dispatch 'hl.dsp.focus({ workspace = 1 })'"),
    ("Área 2", "lucide:layout-grid", NAV, "hyprctl dispatch 'hl.dsp.focus({ workspace = 2 })'"),
    ("Área 3", "lucide:layout-grid", NAV, "hyprctl dispatch 'hl.dsp.focus({ workspace = 3 })'"),
    ("Área 4", "lucide:layout-grid", NAV, "hyprctl dispatch 'hl.dsp.focus({ workspace = 4 })'"),
    ("Próxima área", "lucide:arrow-right", NAV, "hyprctl dispatch 'hl.dsp.focus({ workspace = \"m+1\" })'"),
    ("Área anterior", "lucide:arrow-left", NAV, "hyprctl dispatch 'hl.dsp.focus({ workspace = \"m-1\" })'"),
    ("Trocar tema", "lucide:palette", DEVICE, "omarchy theme switcher"),
    ("Próximo fundo", "lucide:image", DEVICE, "omarchy theme bg next"),
    ("Luz noturna", "lucide:moon", DEVICE, "omarchy toggle nightlight"),
    ("Não perturbe", "lucide:bell-off", DEVICE, "omarchy toggle notification silencing"),
    ("Manter ligado", "lucide:coffee", DEVICE, "omarchy toggle idle"),
    ("Saída de som", "lucide:headphones", MEDIA, "omarchy audio output switch"),
    ("Gravar tela", "lucide:video", KEYS, RECORD_SCREEN),
    ("Copiar texto da tela", "lucide:scan-text", KEYS, "omarchy capture text"),
    ("Área de transferência", "lucide:clipboard-list", KEYS, "omarchy menu clipboard"),
    ("Emojis", "lucide:face-slightly-smiling", KEYS, "omarchy menu emoji"),
];

pub(super) fn presets() -> Vec<Preset> {
    ACTIONS
        .iter()
        .map(|&(label, icon, color, command)| Preset {
            category: CATEGORY,
            label,
            icon,
            color,
            action: ButtonAction::RunCommand {
                command: command.into(),
            },
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_action_has_an_icon_and_an_english_name() {
        for p in presets() {
            let known = !crate::graphics::icons::strokes(p.icon).is_empty()
                || crate::graphics::icon_library::find(p.icon).is_some();
            assert!(known, "{}: ícone {} desconhecido", p.label, p.icon);
            assert!(
                crate::strings::has_translation(p.label),
                "{}: sem tradução",
                p.label
            );
        }
    }

    /// Só numa máquina com Omarchy: cada comando existe nele (pede a ajuda, sem executar).
    /// `cargo test omarchy_commands -- --ignored`
    #[test]
    #[ignore = "precisa do Omarchy instalado"]
    fn omarchy_commands_exist_on_this_machine() {
        for (label, _, _, command) in ACTIONS {
            for part in command.split("||").map(str::trim) {
                let Some(route) = part.strip_prefix("omarchy ") else {
                    continue;
                };
                // "menu toggle root", "capture screenrecording --stop...": só a rota, sem argumentos.
                let route: Vec<&str> = route
                    .split_whitespace()
                    .take_while(|w| !w.starts_with("--") && !w.contains("root"))
                    .take_while(|w| !w.contains('.'))
                    .collect();
                let route = match route.as_slice() {
                    ["menu", "toggle"] => vec!["menu"],
                    other => other.to_vec(),
                };
                let out = std::process::Command::new("omarchy")
                    .args(&route)
                    .arg("--help")
                    .output()
                    .expect("omarchy");
                let text = String::from_utf8_lossy(&out.stdout).into_owned();
                let usage = format!("omarchy {}", route.join(" "));
                assert!(
                    out.status.success() && text.contains(&usage),
                    "{label}: {usage}"
                );
            }
        }
    }
}
