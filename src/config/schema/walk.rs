//! Percorre as ações de uma tecla: as quatro que ela guarda (tocar, segurar, segundo estado, clique
//! duplo) e as que vivem dentro de outras (passos de uma multi-ação). Quem precisa olhar ou mudar
//! todas usa isto, para nenhuma ficar esquecida.
use super::{ButtonAction, ButtonConfig};

impl ButtonAction {
    /// Passa por esta ação e por todas as que estão dentro dela.
    pub fn visit(&self, f: &mut dyn FnMut(&ButtonAction)) {
        f(self);
        match self {
            ButtonAction::MultiAction { steps } => steps.iter().for_each(|s| s.visit(f)),
            ButtonAction::PressHold { tap, hold, .. } => {
                tap.visit(f);
                hold.visit(f);
            }
            ButtonAction::DoubleTap { action, .. } => action.visit(f),
            _ => {}
        }
    }

    /// Como `visit`, podendo trocar cada ação (as de dentro são visitadas depois da de fora).
    pub fn visit_mut(&mut self, f: &mut dyn FnMut(&mut ButtonAction)) {
        f(self);
        match self {
            ButtonAction::MultiAction { steps } => steps.iter_mut().for_each(|s| s.visit_mut(f)),
            ButtonAction::PressHold { tap, hold, .. } => {
                tap.visit_mut(f);
                hold.visit_mut(f);
            }
            ButtonAction::DoubleTap { action, .. } => action.visit_mut(f),
            _ => {}
        }
    }
}

impl ButtonConfig {
    /// As ações da tecla: tocar, segurar, segundo estado e clique duplo.
    pub fn actions(&self) -> impl Iterator<Item = &ButtonAction> {
        std::iter::once(&self.action)
            .chain(&self.long_press_action)
            .chain(&self.toggled_action)
            .chain(&self.double_tap_action)
    }

    /// Apertar a tecla (de algum jeito) faz ou mostra alguma coisa.
    pub fn has_action(&self) -> bool {
        self.actions().any(|a| *a != ButtonAction::None)
    }

    pub fn actions_mut(&mut self) -> impl Iterator<Item = &mut ButtonAction> {
        std::iter::once(&mut self.action)
            .chain(&mut self.long_press_action)
            .chain(&mut self.toggled_action)
            .chain(&mut self.double_tap_action)
    }

    /// Segurar e clique duplo são comportamentos da tecla, não ações. Versões antigas também os
    /// ofereciam como tipo de ação (`PressHold`, `DoubleTap`), que o serviço nunca executou: aqui
    /// viram os campos da tecla, sem passar por cima do que já estiver neles.
    pub(super) fn adopt_gestures(&mut self) {
        loop {
            match std::mem::replace(&mut self.action, ButtonAction::None) {
                ButtonAction::PressHold {
                    tap,
                    hold,
                    threshold_ms,
                } => {
                    self.action = *tap;
                    if self.long_press_action.is_none() && *hold != ButtonAction::None {
                        self.long_press_action = Some(*hold);
                        self.long_press_threshold_ms = threshold_ms;
                    }
                }
                ButtonAction::DoubleTap { action, window_ms } => {
                    if self.double_tap_action.is_none() && *action != ButtonAction::None {
                        self.double_tap_action = Some(*action);
                        self.double_tap_window_ms = window_ms;
                    }
                }
                other => {
                    self.action = other;
                    break;
                }
            }
        }
        // Um gesto dentro de outra ação não tem como acontecer: fica só o que ele faria.
        for a in self.actions_mut() {
            a.visit_mut(&mut |a| loop {
                *a = match std::mem::replace(a, ButtonAction::None) {
                    ButtonAction::PressHold { tap, hold, .. } => {
                        if *tap == ButtonAction::None {
                            *hold
                        } else {
                            *tap
                        }
                    }
                    ButtonAction::DoubleTap { action, .. } => *action,
                    other => {
                        *a = other;
                        break;
                    }
                }
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::AppConfig;
    use super::*;

    fn run(command: &str) -> ButtonAction {
        ButtonAction::RunCommand {
            command: command.into(),
        }
    }

    fn loaded(action: ButtonAction) -> ButtonConfig {
        let mut cfg = AppConfig::default();
        cfg.page_mut().buttons[0].action = action;
        cfg.sanitized().page().buttons[0].clone()
    }

    #[test]
    fn an_old_press_hold_action_becomes_tap_and_hold_of_the_key() {
        let b = loaded(ButtonAction::PressHold {
            tap: Box::new(run("tap")),
            hold: Box::new(run("hold")),
            threshold_ms: 700,
        });
        assert_eq!(b.action, run("tap"));
        assert_eq!(b.long_press_action, Some(run("hold")));
        assert_eq!(b.long_press_threshold_ms, 700);
    }

    #[test]
    fn an_old_double_tap_action_becomes_the_double_tap_of_the_key() {
        let b = loaded(ButtonAction::DoubleTap {
            action: Box::new(run("duplo")),
            window_ms: 250,
        });
        assert_eq!(b.action, ButtonAction::None);
        assert_eq!(b.double_tap_action, Some(run("duplo")));
        assert_eq!(b.double_tap_window_ms, 250);
    }

    #[test]
    fn a_gesture_inside_a_multi_action_keeps_only_what_it_would_do() {
        let b = loaded(ButtonAction::MultiAction {
            steps: vec![ButtonAction::DoubleTap {
                action: Box::new(run("passo")),
                window_ms: 300,
            }],
        });
        assert_eq!(
            b.action,
            ButtonAction::MultiAction {
                steps: vec![run("passo")]
            }
        );
    }

    #[test]
    fn visit_reaches_every_action_of_the_key() {
        let mut b = ButtonConfig::blank();
        b.action = ButtonAction::MultiAction {
            steps: vec![run("a"), run("b")],
        };
        b.long_press_action = Some(run("c"));
        b.toggled_action = Some(run("d"));
        b.double_tap_action = Some(run("e"));
        let mut seen = String::new();
        for a in b.actions() {
            a.visit(&mut |a| {
                if let ButtonAction::RunCommand { command } = a {
                    seen.push_str(command);
                }
            });
        }
        assert_eq!(seen, "abcde");
    }
}
