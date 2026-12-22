use super::action_kind::ActionKind;
use crate::config::schema::{ButtonAction, Metric, ObsCommand};

/// Ação pronta da biblioteca: aplicada a um botão define ação, ícone, rótulo e cor de fundo.
/// Destino falso do preset "Pasta": aplicar cria a pasta e aponta a tecla para ela.
pub(crate) const NEW_FOLDER: u64 = u64::MAX;

#[derive(Clone, Debug)]
pub struct Preset {
    pub category: &'static str,
    pub label: &'static str,
    pub icon: &'static str,
    pub color: [u8; 3],
    pub action: ButtonAction,
}

const MEDIA: [u8; 3] = [154, 74, 120];
const KEYS: [u8; 3] = [68, 105, 159];
const APPS: [u8; 3] = [63, 138, 106];
const WEB: [u8; 3] = [168, 120, 44];
const NAV: [u8; 3] = [111, 88, 184];
/// Teclas que mexem no próprio aparelho (brilho) ou mostram algo vivo (relógio).
const DEVICE: [u8; 3] = [52, 60, 78];
/// Teclas do OBS Studio.
const OBS: [u8; 3] = [40, 44, 58];
/// Cor da categoria de uma ação (a mesma da biblioteca); `None` para tecla sem ação.
pub(crate) fn category_color(action: &ButtonAction) -> Option<[u8; 3]> {
    Some(match action {
        ButtonAction::None => return None,
        ButtonAction::MediaKey { .. }
        | ButtonAction::OpenMixer
        | ButtonAction::PlaySound { .. } => MEDIA,
        ButtonAction::Hotkey { .. }
        | ButtonAction::TypeText { .. }
        | ButtonAction::MultiAction { .. }
        | ButtonAction::Delay { .. }
        | ButtonAction::RunCommand { .. } => KEYS,
        ButtonAction::OpenUrl { .. } => WEB,
        ButtonAction::LaunchApp { .. } => APPS,
        ButtonAction::HttpWebhook { .. } => WEB,
        ButtonAction::SwitchPage { .. }
        | ButtonAction::SwitchProfile { .. }
        | ButtonAction::NextPage
        | ButtonAction::PreviousPage => NAV,
        ButtonAction::Brightness { .. } | ButtonAction::Clock | ButtonAction::Monitor { .. } => {
            DEVICE
        }
        ButtonAction::Obs { .. } => OBS,
        ButtonAction::PressHold { .. } => KEYS,
        ButtonAction::DoubleTap { .. } => KEYS,
        ButtonAction::SoundBank { .. } => MEDIA,
        ButtonAction::PlaySoundBank { .. } => MEDIA,
        ButtonAction::StopAllSounds => MEDIA,
    })
}

/// Cores oferecidas no seletor do inspetor (a última é o grafite neutro).
pub const SWATCHES: [[u8; 3]; 7] = [MEDIA, KEYS, APPS, WEB, NAV, [42, 47, 58], [0, 0, 0]];

fn hotkey(keys: &[&str]) -> ButtonAction {
    ButtonAction::Hotkey {
        keys: keys.iter().map(std::string::ToString::to_string).collect(),
    }
}

fn media(key: &str) -> ButtonAction {
    ButtonAction::MediaKey { key: key.into() }
}

fn app(path: &str) -> ButtonAction {
    ButtonAction::LaunchApp {
        path: path.into(),
        args: vec![],
    }
}

/// "Área de trabalho" é o Win+D; no Linux o Super+D de cada ambiente faz outra coisa (no Omarchy,
/// nada), então a ação não aparece.
#[cfg(not(windows))]
const WINDOWS_ONLY: [&str; 4] = [
    "Calculadora",
    "Bloco de notas",
    "Explorador",
    "Área de trabalho",
];

/// Win+Shift+S no Windows; no Linux a tecla Print, que GNOME, KDE e Omarchy ligam à captura.
fn screenshot() -> ButtonAction {
    #[cfg(windows)]
    return hotkey(&["meta", "shift", "s"]);
    #[cfg(not(windows))]
    return hotkey(&["print"]);
}

/// Win+L no Windows; no Linux o `loginctl`, que pede ao gerenciador de sessão para bloquear
/// (o Super+L do Linux não é padrão: no Omarchy, por exemplo, não bloqueia).
fn lock_screen() -> ButtonAction {
    #[cfg(windows)]
    return hotkey(&["meta", "l"]);
    #[cfg(not(windows))]
    return ButtonAction::LaunchApp {
        path: "loginctl".into(),
        args: vec!["lock-session".into()],
    };
}

fn open_url(url: &str) -> ButtonAction {
    ButtonAction::OpenUrl { url: url.into() }
}

impl Preset {
    /// "Aplicativo...": ação de abrir programa ainda sem caminho; quem escolhe o programa é o usuário.
    pub fn creates_folder(&self) -> bool {
        self.action == ButtonAction::SwitchPage { page: NEW_FOLDER }
    }

    pub fn opens_app_picker(&self) -> bool {
        matches!(&self.action, ButtonAction::LaunchApp { path, .. } if path.is_empty())
    }
}

/// Preset do OBS: o nome e o ícone do comando.
fn obs(command: ObsCommand) -> Preset {
    Preset {
        category: "OBS",
        label: super::obs_ui::command_label(command),
        icon: super::obs_ui::command_icon(command),
        color: OBS,
        action: ButtonAction::Obs {
            command,
            target: String::new(),
        },
    }
}

/// O que a biblioteca oferece nesta máquina: as ações de sempre e, no Omarchy, as dele.
pub fn available() -> Vec<Preset> {
    let mut list = presets();
    if crate::platform::omarchy::installed() {
        list.extend(omarchy::presets());
        in_order(&mut list);
    }
    list
}

pub fn presets() -> Vec<Preset> {
    let p = |category, label, icon, color, action| Preset {
        category,
        label,
        icon,
        color,
        action,
    };
    let list = vec![
        p("Mídia", "Play/Pause", "play", MEDIA, media("playpause")),
        p("Mídia", "Próxima", "next", MEDIA, media("next")),
        p("Mídia", "Anterior", "prev", MEDIA, media("prev")),
        p("Mídia", "Vol +", "volup", MEDIA, media("volup")),
        p("Mídia", "Vol -", "voldown", MEDIA, media("voldown")),
        p("Mídia", "Mudo", "mute", MEDIA, media("mute")),
        p("Mídia", "Mic mudo", "lucide:mic", MEDIA, media("micmute")),
        p("Mídia", "Mixer", "mixer", MEDIA, ButtonAction::OpenMixer),
        p(
            "Mídia",
            "Tocar som",
            "lucide:audio-lines",
            MEDIA,
            ButtonAction::PlaySound {
                path: String::new(),
            },
        ),
        p(
            "Mídia",
            "Parar todos os sons",
            "lucide:circle-stop",
            MEDIA,
            ButtonAction::StopAllSounds,
        ),
        p(
            "Teclado",
            "Atalho",
            "keyboard",
            KEYS,
            ActionKind::Hotkey.default_action(),
        ),
        p(
            "Teclado",
            "Digitar texto",
            "lucide:type",
            KEYS,
            ActionKind::TypeText.default_action(),
        ),
        p(
            "Teclado",
            "Multi-ação",
            "lucide:list-ordered",
            KEYS,
            ActionKind::Multi.default_action(),
        ),
        p("Sistema", "Captura", "lucide:camera", KEYS, screenshot()),
        p(
            "Sistema",
            "Área de trabalho",
            "page",
            KEYS,
            hotkey(&["meta", "d"]),
        ),
        p("Sistema", "Bloquear", "lock", KEYS, lock_screen()),
        p("Aplicativos", "Calculadora", "calc", APPS, app("calc")),
        p(
            "Aplicativos",
            "Bloco de notas",
            "page",
            APPS,
            app("notepad"),
        ),
        p("Aplicativos", "Explorador", "folder", APPS, app("explorer")),
        p("Aplicativos", "Aplicativo...", "app", APPS, app("")),
        p(
            "Aplicativos",
            "Comando",
            "lucide:terminal",
            APPS,
            ButtonAction::RunCommand {
                command: String::new(),
            },
        ),
        p("Web", "Abrir site", "globe", WEB, open_url("https://")),
        p(
            "Web",
            "Webhook",
            "lucide:webhook",
            WEB,
            ButtonAction::HttpWebhook {
                url: String::new(),
                method: "POST".into(),
                body: None,
            },
        ),
        p(
            "Navegação",
            "Pasta",
            "folder",
            NAV,
            ButtonAction::SwitchPage { page: NEW_FOLDER },
        ),
        p(
            "Navegação",
            "Ir para página",
            "page",
            NAV,
            ActionKind::SwitchPage.default_action(),
        ),
        p(
            "Navegação",
            "Próxima página",
            "next",
            NAV,
            ActionKind::NextPage.default_action(),
        ),
        p(
            "Navegação",
            "Página anterior",
            "prev",
            NAV,
            ActionKind::PreviousPage.default_action(),
        ),
        p(
            "Navegação",
            "Trocar perfil",
            "user",
            NAV,
            ActionKind::SwitchProfile.default_action(),
        ),
        p(
            "Aparelho",
            "Brilho +",
            "lucide:sun",
            DEVICE,
            ButtonAction::Brightness { delta: 10 },
        ),
        p(
            "Aparelho",
            "Brilho −",
            "lucide:sun-dim",
            DEVICE,
            ButtonAction::Brightness { delta: -10 },
        ),
        p(
            "Aparelho",
            "Relógio",
            "lucide:clock",
            DEVICE,
            ButtonAction::Clock,
        ),
        p(
            "Aparelho",
            "Monitor",
            "lucide:activity",
            DEVICE,
            ButtonAction::Monitor {
                metric: Metric::Overview,
            },
        ),
        obs(ObsCommand::Record),
        obs(ObsCommand::Stream),
        obs(ObsCommand::Scene),
        obs(ObsCommand::Mute),
        obs(ObsCommand::RecordPause),
        obs(ObsCommand::VirtualCam),
        obs(ObsCommand::ReplaySave),
    ];
    // Calculadora, Bloco de notas e Explorador são programas do Windows (no Linux o nome muda
    // de uma distribuição para outra: o usuário escolhe em "Aplicativo..."), e Área de trabalho é o Win+D.
    #[cfg(not(windows))]
    let mut list: Vec<Preset> = list
        .into_iter()
        .filter(|preset| !WINDOWS_ONLY.contains(&preset.label))
        .collect();
    #[cfg(windows)]
    let mut list = list;
    in_order(&mut list);
    list
}

/// O mais usado num stream deck primeiro; atalhos do sistema por último.
fn in_order(list: &mut [Preset]) {
    list.sort_by_key(|p| {
        CATEGORY_ORDER
            .iter()
            .position(|c| *c == p.category)
            .unwrap_or(CATEGORY_ORDER.len())
    });
}

/// Ordem das seções da biblioteca (a ordenação é estável: dentro de cada uma, a da lista).
const CATEGORY_ORDER: [&str; 10] = [
    "Mídia",
    "Aplicativos",
    "Teclado",
    omarchy::CATEGORY,
    "Web",
    "OBS",
    "Navegação",
    "Aparelho",
    "Sistema",
    "",
];

mod omarchy;

#[cfg(test)]
mod tests {
    use super::*;

    /// Todo tipo de ação do inspetor tem ao menos uma entrada na biblioteca.
    #[test]
    fn the_library_offers_every_kind_of_action() {
        let list = presets();
        for kind in ActionKind::PICKER {
            let found = list.iter().any(|p| ActionKind::of(&p.action) == kind);
            assert!(found || kind == ActionKind::None, "{kind:?}");
        }
    }

    /// No Linux o Super não tem significado padrão (Win+D, Win+L, Win+Shift+S são do Windows).
    #[cfg(not(windows))]
    #[test]
    fn linux_presets_do_not_send_windows_key_shortcuts() {
        for p in presets() {
            if let ButtonAction::Hotkey { keys } = &p.action {
                assert!(!keys.iter().any(|k| k == "meta"), "{}", p.label);
            }
        }
        assert!(presets().iter().all(|p| p.label != "Área de trabalho"));
    }

    #[test]
    fn every_preset_uses_a_known_icon() {
        for p in presets() {
            let known = !crate::graphics::icons::strokes(p.icon).is_empty()
                || crate::graphics::icon_library::find(p.icon).is_some();
            assert!(known, "{}: ícone {} desconhecido", p.label, p.icon);
        }
    }

    #[test]
    fn every_hotkey_and_media_preset_uses_parsable_keys() {
        for p in presets() {
            let keys = match &p.action {
                ButtonAction::Hotkey { keys } => keys.clone(),
                // O mudo do microfone não passa pelo teclado: o serviço o trata à parte.
                ButtonAction::MediaKey { key } if key == crate::config::schema::MIC_MUTE_KEY => {
                    continue
                }
                ButtonAction::MediaKey { key } => vec![key.clone()],
                _ => continue,
            };
            for k in keys {
                assert!(
                    crate::engine::actions::is_valid_key(&k),
                    "{}: tecla inválida {k}",
                    p.label
                );
            }
        }
    }
}
