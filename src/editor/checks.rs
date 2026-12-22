//! Diz o que falta numa tecla para ela funcionar (atalho vazio, programa ausente, URL inválida...).
use crate::config::schema::{ButtonAction, ButtonConfig};
use crate::editor::action_ui::Targets;
use crate::engine;
use crate::engine::actions::is_web_url;

/// Motivo de "Testar" ficar desligado numa tecla sem ação.
pub(crate) const NO_ACTION: &str = "Esta tecla ainda não tem ação";

/// Primeiro problema da tecla, em texto para o usuário; `None` se ela pode ser usada.
pub(crate) fn button_problem(b: &ButtonConfig, targets: &Targets) -> Option<&'static str> {
    if let Some(problem) = action_problem(&b.action, targets) {
        return Some(problem);
    }
    let long = match &b.long_press_action {
        Some(ButtonAction::None) => Some("Escolha a ação ao segurar, ou desative-a"),
        Some(long) => action_problem(long, targets),
        None => None,
    };
    long.or_else(|| match &b.double_tap_action {
        Some(ButtonAction::None) => Some("Escolha a ação do clique duplo, ou desative-a"),
        Some(double) => action_problem(double, targets),
        None => None,
    })
    .or_else(|| match &b.toggled_action {
        Some(ButtonAction::None) => Some("Escolha a ação do segundo toque, ou desative-a"),
        Some(second) => action_problem(second, targets),
        None => None,
    })
}

/// Problema de uma ação. "Nenhuma" não é problema: a tecla só não faz nada.
pub(crate) fn action_problem(a: &ButtonAction, targets: &Targets) -> Option<&'static str> {
    match a {
        ButtonAction::Hotkey { keys } if keys.is_empty() => {
            Some("Atalho vazio: grave ou digite as teclas")
        }
        ButtonAction::Hotkey { keys } if !keys.iter().all(|k| engine::actions::is_valid_key(k)) => {
            Some("O atalho tem uma tecla desconhecida")
        }
        ButtonAction::Obs { command, target }
            if command.needs_target() && target.trim().is_empty() =>
        {
            Some("Escolha a cena ou a entrada do OBS")
        }
        ButtonAction::PlaySound { path } if path.trim().is_empty() => {
            Some("Escolha o arquivo de som")
        }
        ButtonAction::PlaySoundBank { bank, index, .. }
            if targets
                .sound_banks()
                .get(bank)
                .is_none_or(|sounds| *index >= sounds.len()) =>
        {
            Some("Escolha o banco e o som")
        }
        ButtonAction::RunCommand { command } if command.trim().is_empty() => {
            Some("Digite o comando que a tecla roda")
        }
        ButtonAction::LaunchApp { path, .. } if path.trim().is_empty() => {
            Some("Escolha o programa que a tecla abre")
        }
        ButtonAction::HttpWebhook { url, .. } | ButtonAction::OpenUrl { url }
            if !is_web_url(url) =>
        {
            Some("A URL precisa começar com http:// ou https://")
        }
        ButtonAction::SwitchPage { page } if !targets.has_page(*page) => {
            Some("Escolha a página de destino")
        }
        ButtonAction::SwitchProfile { profile } if !targets.has_profile(*profile) => {
            Some("Escolha o perfil de destino")
        }
        ButtonAction::MultiAction { steps } if steps.is_empty() => {
            Some("Adicione ao menos um passo à multi-ação")
        }
        ButtonAction::MultiAction { steps } => {
            steps.iter().find_map(|step| action_problem(step, targets))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::schema::AppConfig;

    fn targets() -> Targets {
        Targets::from(&AppConfig::default())
    }

    fn hotkey(keys: &[&str]) -> ButtonAction {
        ButtonAction::Hotkey {
            keys: keys.iter().map(|k| k.to_string()).collect(),
        }
    }

    #[test]
    fn a_multi_action_reports_no_steps_and_a_broken_step() {
        let t = targets();
        let multi = |steps| ButtonAction::MultiAction { steps };
        assert!(action_problem(&multi(vec![]), &t).is_some());
        assert!(action_problem(&multi(vec![hotkey(&["ctrl", "c"]), hotkey(&[])]), &t).is_some());
        assert_eq!(
            action_problem(&multi(vec![hotkey(&["ctrl", "c"])]), &t),
            None
        );
    }

    #[test]
    fn a_second_touch_without_an_action_is_reported() {
        let mut b = ButtonConfig::blank();
        b.action = hotkey(&["ctrl", "c"]);
        assert_eq!(button_problem(&b, &targets()), None);
        b.toggled_action = Some(ButtonAction::None);
        assert!(button_problem(&b, &targets()).is_some());
    }

    fn webhook(url: &str) -> ButtonAction {
        ButtonAction::HttpWebhook {
            url: url.into(),
            method: "GET".into(),
            body: None,
        }
    }

    #[test]
    fn an_empty_or_unknown_hotkey_is_a_problem() {
        let t = targets();
        assert!(action_problem(&hotkey(&[]), &t).is_some());
        assert!(action_problem(&hotkey(&["ctrl", "nada"]), &t).is_some());
        assert_eq!(action_problem(&hotkey(&["ctrl", "c"]), &t), None);
    }

    #[test]
    fn a_webhook_needs_an_http_url() {
        let t = targets();
        assert!(action_problem(&webhook(""), &t).is_some());
        assert!(action_problem(&webhook("https://"), &t).is_some());
        assert!(action_problem(&webhook("ftp://host"), &t).is_some());
        assert_eq!(action_problem(&webhook(" HTTPS://host/a "), &t), None);
    }

    #[test]
    fn a_bank_sound_needs_a_bank_that_has_it() {
        let mut cfg = AppConfig::default();
        cfg.page_mut().buttons[0].action = ButtonAction::SoundBank {
            name: "Risos".into(),
            sounds: vec!["/a.ogg".into()],
        };
        let t = Targets::from(&cfg);
        let play = |bank: &str, index| ButtonAction::PlaySoundBank {
            bank: bank.into(),
            index,
            volume: 1.0,
        };
        assert_eq!(action_problem(&play("Risos", 0), &t), None);
        assert!(action_problem(&play("Risos", 1), &t).is_some());
        assert!(action_problem(&play("", 0), &t).is_some());
    }

    #[test]
    fn a_launch_needs_a_program() {
        let t = targets();
        let empty = ButtonAction::LaunchApp {
            path: "  ".into(),
            args: vec![],
        };
        assert!(action_problem(&empty, &t).is_some());
        let notepad = ButtonAction::LaunchApp {
            path: "notepad".into(),
            args: vec![],
        };
        assert_eq!(action_problem(&notepad, &t), None);
    }

    #[test]
    fn navigation_needs_an_existing_target() {
        let cfg = AppConfig::default();
        let t = Targets::from(&cfg);
        let page = cfg.profiles[0].pages[0].id;
        let missing = u64::MAX;
        assert_eq!(action_problem(&ButtonAction::SwitchPage { page }, &t), None);
        let gone = ButtonAction::SwitchPage { page: missing };
        assert!(action_problem(&gone, &t).is_some());
        let gone = ButtonAction::SwitchProfile { profile: missing };
        assert!(action_problem(&gone, &t).is_some());
    }

    #[test]
    fn every_message_has_an_english_translation() {
        let t = targets();
        let missing = u64::MAX;
        let broken = [
            hotkey(&[]),
            hotkey(&["nada"]),
            webhook(""),
            ButtonAction::LaunchApp {
                path: String::new(),
                args: vec![],
            },
            ButtonAction::SwitchPage { page: missing },
            ButtonAction::SwitchProfile { profile: missing },
        ];
        let mut b = ButtonConfig::blank();
        b.long_press_action = Some(ButtonAction::None);
        let messages = broken
            .iter()
            .filter_map(|a| action_problem(a, &t))
            .chain(button_problem(&b, &t))
            .chain([NO_ACTION]);
        for msg in messages {
            assert!(crate::strings::has_translation(msg), "sem tradução: {msg}");
        }
    }

    #[test]
    fn no_action_is_fine_but_an_enabled_empty_long_press_is_not() {
        let t = targets();
        let mut b = ButtonConfig::blank();
        assert_eq!(button_problem(&b, &t), None);
        b.long_press_action = Some(ButtonAction::None);
        assert!(button_problem(&b, &t).is_some());
        b.long_press_action = Some(hotkey(&[]));
        assert!(button_problem(&b, &t).is_some());
        b.long_press_action = Some(hotkey(&["f5"]));
        assert_eq!(button_problem(&b, &t), None);
    }
}
