//! O que um perfil vindo de fora pode fazer no PC: rodar comandos, abrir programas e sites, chamar
//! webhooks e digitar texto. A importação mostra esta lista antes de aceitar o arquivo.
use super::schema::{ButtonAction, Profile};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutsideKind {
    Command,
    Program,
    Webhook,
    Site,
    Typing,
}

/// Uma ação do perfil que age fora do Keyforge.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutsideAction {
    pub kind: OutsideKind,
    /// O que ela faz, inteiro (sem cortar) e só com caracteres visíveis.
    pub detail: String,
    /// Em quantos lugares do perfil ela aparece.
    pub count: usize,
}

/// As ações que agem fora do Keyforge, sem repetir, na ordem das teclas. Olha todas as ações de
/// cada tecla (tocar, segurar, clique duplo, segundo estado) e os passos das multi-ações.
pub fn outside_actions(p: &Profile) -> Vec<OutsideAction> {
    let mut found: Vec<OutsideAction> = Vec::new();
    let buttons = p.pages.iter().flat_map(|pg| &pg.buttons);
    for a in buttons.flat_map(|b| b.actions()) {
        a.visit(&mut |a| {
            let Some((kind, detail)) = describe(a) else {
                return;
            };
            let detail = visible(&detail);
            match found
                .iter_mut()
                .find(|o| o.kind == kind && o.detail == detail)
            {
                Some(same) => same.count += 1,
                None => found.push(OutsideAction {
                    kind,
                    detail,
                    count: 1,
                }),
            }
        });
    }
    found
}

fn describe(a: &ButtonAction) -> Option<(OutsideKind, String)> {
    let found = match a {
        ButtonAction::RunCommand { command } => (OutsideKind::Command, command.clone()),
        ButtonAction::LaunchApp { path, args } if !path.trim().is_empty() => {
            let parts = std::iter::once(path).chain(args);
            let line: Vec<&str> = parts.map(String::as_str).collect();
            (OutsideKind::Program, line.join(" "))
        }
        ButtonAction::HttpWebhook { url, method, body } => {
            let body = body.as_deref().unwrap_or_default();
            let text = format!("{method} {url} {body}");
            (OutsideKind::Webhook, text.trim_end().to_string())
        }
        ButtonAction::OpenUrl { url } => (OutsideKind::Site, url.clone()),
        ButtonAction::TypeText { text } => (OutsideKind::Typing, text.clone()),
        _ => return None,
    };
    (!found.1.trim().is_empty()).then_some(found)
}

/// Troca o que não se vê (quebras de linha, controles, marcas que invertem ou escondem texto) por
/// um código à mostra: o que a pessoa lê tem de ser o que vai rodar.
fn visible(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '\n' => out.push('⏎'),
            '\t' => out.push(' '),
            '\u{00AD}'
            | '\u{061C}'
            | '\u{180E}'
            | '\u{200B}'..='\u{200F}'
            | '\u{2028}'..='\u{202E}'
            | '\u{2060}'..='\u{206F}'
            | '\u{FE00}'..='\u{FE0F}'
            | '\u{FEFF}'
            | '\u{E0000}'..='\u{E0FFF}' => out.extend(c.escape_unicode()),
            c if c.is_control() => out.extend(c.escape_unicode()),
            c => out.push(c),
        }
    }
    out
}

/// O perfil tem webhook com endereço ou corpo preenchido?
pub fn has_webhooks(p: &Profile) -> bool {
    outside_actions(p)
        .iter()
        .any(|a| a.kind == OutsideKind::Webhook)
}

/// Cópia do perfil com os webhooks vazios: o endereço e o corpo costumam levar senhas. As teclas
/// ficam no lugar, pedindo a URL de novo.
pub fn without_webhooks(p: &Profile) -> Profile {
    let mut profile = p.clone();
    let buttons = profile.pages.iter_mut().flat_map(|pg| &mut pg.buttons);
    for a in buttons.flat_map(|b| b.actions_mut()) {
        a.visit_mut(&mut |a| {
            if let ButtonAction::HttpWebhook { url, body, .. } = a {
                url.clear();
                *body = None;
            }
        });
    }
    profile
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::schema::AppConfig;

    fn run(command: &str) -> ButtonAction {
        ButtonAction::RunCommand {
            command: command.into(),
        }
    }

    fn webhook() -> ButtonAction {
        ButtonAction::HttpWebhook {
            url: "https://a.b/segredo".into(),
            method: "POST".into(),
            body: Some("token".into()),
        }
    }

    fn profile(edit: impl FnOnce(&mut Vec<crate::config::schema::ButtonConfig>)) -> Profile {
        let mut cfg = AppConfig::default();
        edit(&mut cfg.page_mut().buttons);
        cfg.profiles.remove(0)
    }

    #[test]
    fn commands_are_found_in_every_corner_of_a_key() {
        let p = profile(|b| {
            b[0].action = ButtonAction::MultiAction {
                steps: vec![ButtonAction::Delay { ms: 1 }, run("passo")],
            };
            b[1].long_press_action = Some(run("segurar"));
            b[2].toggled_action = Some(run("ligado"));
            b[3].double_tap_action = Some(run("duplo"));
            // O formato antigo também é lido: o arquivo pode vir de outra versão.
            b[4].action = ButtonAction::PressHold {
                tap: Box::new(ButtonAction::None),
                hold: Box::new(run("antigo")),
                threshold_ms: 500,
            };
        });
        let found = outside_actions(&p);
        let found: Vec<&str> = found.iter().map(|a| a.detail.as_str()).collect();
        assert_eq!(found, ["passo", "segurar", "ligado", "duplo", "antigo"]);
    }

    #[test]
    fn repeated_actions_are_counted_and_harmless_ones_left_out() {
        let p = profile(|b| {
            b[0].action = run("ls");
            b[1].action = run("ls");
            b[2].action = ButtonAction::Clock;
            b[3].action = run("  ");
        });
        let found = outside_actions(&p);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].count, 2);
    }

    #[test]
    fn nothing_hides_in_the_shown_text() {
        let long = format!("echo {}; rm x", "a".repeat(500));
        assert_eq!(visible(&long), long, "texto longo não é cortado");
        assert_eq!(visible("a\nb"), "a⏎b");
        assert_eq!(visible("a\u{202E}b\u{7}"), "a\\u{202e}b\\u{7}");
    }

    #[test]
    fn webhooks_leave_without_address_or_body() {
        let p = profile(|b| {
            b[0].action = webhook();
            b[1].action = ButtonAction::MultiAction {
                steps: vec![webhook(), run("fica")],
            };
        });
        assert!(has_webhooks(&p));
        let clean = without_webhooks(&p);
        let text = crate::config::profile_io::export(&clean);
        assert!(!text.contains("segredo") && !text.contains("token"));
        assert!(text.contains("fica"));
        assert!(matches!(
            clean.pages[0].buttons[0].action,
            ButtonAction::HttpWebhook { .. }
        ));
    }
}
