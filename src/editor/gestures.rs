//! Os três gestos de uma tecla no inspetor (tocar, segurar, dois toques): um seletor só, e embaixo
//! a ação do gesto escolhido. "Nenhuma" é o jeito de desligar segurar e dois toques.
use super::action_ui::{action_editor, launch_advanced, PaneCtx, MAIN_ACTION_ID};
use super::panes::fill_slider_width;
use super::picker::{app_buttons, AppPicker};
use super::theme::{self, Palette};
use super::widgets;
use crate::config::schema::{ButtonAction, ButtonConfig};
use crate::strings::{t, tf};
use eframe::egui;

/// Tempo entre os toques de um clique duplo recém-ligado (o toque simples espera esse tempo).
const DOUBLE_TAP_WINDOW_MS: u64 = 300;
/// Margem e filete do trilho do seletor (3 + 1 px de cada lado) e o vão entre dois itens.
const TRACK_EDGES: f32 = 8.0;
const SEGMENT_GAP: f32 = 2.0;
/// Ponto dos gestos em uso.
const DOT_RADIUS: f32 = 2.5;
const DOT_INSET: f32 = 7.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Gesture {
    #[default]
    Tap,
    Hold,
    Double,
}

impl Gesture {
    pub(crate) const ALL: [(Self, &'static str); 3] = [
        (Self::Tap, "Tocar"),
        (Self::Hold, "Segurar"),
        (Self::Double, "2 toques"),
    ];

    /// Segurar e dois toques são opcionais: o seletor marca os que esta tecla usa.
    fn is_extra_in_use(self, b: &ButtonConfig) -> bool {
        match self {
            Self::Tap => false,
            Self::Hold => b.long_press_action.is_some(),
            Self::Double => b.double_tap_action.is_some(),
        }
    }
}

/// Seletor do gesto, na largura do painel; o que está em uso leva um ponto (e "em uso" na fala).
pub(super) fn gesture_bar(
    ui: &mut egui::Ui,
    b: &ButtonConfig,
    current: &mut Gesture,
    pal: &Palette,
    accent: egui::Color32,
) {
    let count = Gesture::ALL.len() as f32;
    let width = (ui.available_width() - TRACK_EDGES - SEGMENT_GAP * (count - 1.0)) / count;
    widgets::segmented(ui, pal, |ui| {
        for (gesture, name) in Gesture::ALL {
            let on = *current == gesture;
            let used = gesture.is_extra_in_use(b);
            let resp = widgets::segment(ui, name, on, width, pal);
            if used {
                // No canto, sem ocupar largura: com o ponto no texto, o painel estreito estourava.
                let at = resp.rect.right_top() + egui::vec2(-DOT_INSET, DOT_INSET);
                let ink = theme::ink(accent, pal);
                ui.painter().circle_filled(at, DOT_RADIUS, ink);
                let spoken = tf("{}, em uso", &[&t(name)]);
                resp.widget_info(|| {
                    egui::WidgetInfo::selected(egui::Role::Tab, true, on, spoken.as_str())
                });
            }
            if resp.clicked() {
                *current = gesture;
            }
        }
    });
}

/// A ação do gesto escolhido e, em segurar e dois toques, o tempo dele.
pub(super) fn gesture_pane(
    ui: &mut egui::Ui,
    cx: &PaneCtx,
    gesture: Gesture,
    b: &mut ButtonConfig,
    rec: &mut Option<&'static str>,
    picker: &mut AppPicker,
    open_page: &mut Option<u64>,
) -> bool {
    match gesture {
        Gesture::Tap => tap_body(ui, cx, b, rec, picker, open_page),
        Gesture::Hold => hold_body(ui, cx, b, rec),
        Gesture::Double => double_body(ui, cx, b, rec),
    }
}

fn tap_body(
    ui: &mut egui::Ui,
    cx: &PaneCtx,
    b: &mut ButtonConfig,
    rec: &mut Option<&'static str>,
    picker: &mut AppPicker,
    open_page: &mut Option<u64>,
) -> bool {
    let pal = cx.pal;
    let before = b.action.clone();
    let mut changed = action_editor(ui, cx, MAIN_ACTION_ID, &mut b.action, rec);
    if b.action != before {
        super::favicon::action_changed(b, &before);
    }
    // Ir até a página (ou pasta) de destino para montar as teclas dela.
    if let ButtonAction::SwitchPage { page } = b.action {
        let kind = widgets::ButtonKind::Secondary;
        let arrow = Some("lucide:arrow-right");
        if cx.targets.has_page(page)
            && widgets::button(ui, arrow, "Abrir esta página", kind, true, 0.0, pal).clicked()
        {
            *open_page = Some(page);
        }
    }
    if matches!(b.action, ButtonAction::LaunchApp { .. }) {
        changed |= app_buttons(ui, b, picker, pal);
        if let ButtonAction::LaunchApp { path, args } = &mut b.action {
            changed |= launch_advanced(ui, pal, MAIN_ACTION_ID, path, args);
        }
    }
    changed
}

/// Ação que pode não existir: escolher um tipo a liga, escolher "Nenhuma" a desliga.
fn optional_action(
    ui: &mut egui::Ui,
    cx: &PaneCtx,
    id: &'static str,
    slot: &mut Option<ButtonAction>,
    rec: &mut Option<&'static str>,
) -> bool {
    let mut action = slot.clone().unwrap_or(ButtonAction::None);
    let edited = action_editor(ui, cx, id, &mut action, rec);
    let next = (action != ButtonAction::None).then_some(action);
    // Uma config antiga pode ter o gesto ligado sem ação: ao abrir, vira desligado.
    let changed = edited || *slot != next;
    *slot = next;
    changed
}

fn hold_body(
    ui: &mut egui::Ui,
    cx: &PaneCtx,
    b: &mut ButtonConfig,
    rec: &mut Option<&'static str>,
) -> bool {
    let mut changed = optional_action(ui, cx, "lact", &mut b.long_press_action, rec);
    if b.long_press_action.is_none() {
        return changed;
    }
    let label = widgets::section(ui, "Segurar a partir de", cx.pal);
    fill_slider_width(ui, "2000 ms");
    let mut threshold = b.long_press_threshold_ms as f32;
    if widgets::slider(ui, &mut threshold, 100.0..=2000.0, " ms")
        .labelled_by(label)
        .changed()
    {
        b.long_press_threshold_ms = threshold as u64;
        changed = true;
    }
    changed
}

fn double_body(
    ui: &mut egui::Ui,
    cx: &PaneCtx,
    b: &mut ButtonConfig,
    rec: &mut Option<&'static str>,
) -> bool {
    let was_on = b.double_tap_action.is_some();
    let mut changed = optional_action(ui, cx, "dact", &mut b.double_tap_action, rec);
    if b.double_tap_action.is_none() {
        return changed;
    }
    if !was_on {
        b.double_tap_window_ms = DOUBLE_TAP_WINDOW_MS;
    }
    let label = widgets::section(ui, "Tempo entre os toques", cx.pal);
    fill_slider_width(ui, "1000 ms");
    let mut window = b.double_tap_window_ms as f32;
    if widgets::slider(ui, &mut window, 150.0..=1000.0, " ms")
        .labelled_by(label)
        .on_hover_text(t(
            "O toque simples desta tecla espera esse tempo antes de agir, para saber se vem o segundo.",
        ))
        .changed()
    {
        b.double_tap_window_ms = window as u64;
        changed = true;
    }
    changed
}
