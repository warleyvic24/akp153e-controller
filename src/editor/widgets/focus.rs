//! Anel de foco do teclado.
use super::*;

const FOCUS_RING_GAP: f32 = 2.0;
const FOCUS_RING_RADIUS: f32 = 10.0;
const FOCUS_RING_WIDTH: f32 = 2.0;
const FOCUS_RING_OUTER: Color32 = Color32::from_rgb(20, 24, 36);

/// Chave (em `ctx.data`) do campo de texto focado no quadro: o anel de teclado o deixa em paz.
pub(super) const TEXT_FOCUS_KEY: &str = "kf-text-focus";
/// Chave do modo de navegação: teclado (Tab) mostra o anel de foco; o ponteiro o esconde.
const KEYBOARD_NAV_KEY: &str = "kf-keyboard-nav";

/// Anel de foco do teclado em dois tons (branco por dentro, escuro por fora): aparece sobre qualquer
/// fundo, inclusive as teclas, que são escuras nos dois temas (um anel só na cor do texto sumia no
/// tema claro). Fica distinto de hover (tinta) e de seleção (brilho de destaque).
///
/// Como o `:focus-visible` da web: aparece quando se navega pelo teclado (Tab, setas) e some ao
/// usar o ponteiro, para um clique de mouse não deixar um contorno branco no botão. Campos de
/// texto têm o próprio halo (`field_focus`) e não ganham um segundo anel.
pub fn focus_ring(ctx: &egui::Context) {
    let (keys, pointer) = ctx.input(|i| {
        let nav = [
            egui::Key::Tab,
            egui::Key::ArrowUp,
            egui::Key::ArrowDown,
            egui::Key::ArrowLeft,
            egui::Key::ArrowRight,
        ];
        (
            nav.iter().any(|k| i.key_pressed(*k)),
            i.pointer.any_pressed(),
        )
    });
    let nav_key = egui::Id::unique(KEYBOARD_NAV_KEY);
    let text_key = egui::Id::unique(TEXT_FOCUS_KEY);
    let keyboard = ctx.data_mut(|d| {
        let mode = d.get_temp_mut_or(nav_key, false);
        if keys {
            *mode = true;
        } else if pointer {
            *mode = false;
        }
        *mode
    });
    let focused = ctx.memory(eframe::egui::Memory::focused);
    let text_field = ctx
        .data_mut(|d| d.remove_temp::<Option<egui::Id>>(text_key))
        .flatten();
    let Some((id, rect)) = focused
        .filter(|id| keyboard && text_field != Some(*id))
        .and_then(|id| ctx.read_response(id).map(|r| (id, r.rect)))
    else {
        return;
    };
    // Surge com transição a cada controle novo que recebe o foco.
    let t = ease(ctx, id.with("focus-ring"), true, motion::FAST);
    if t <= 0.0 {
        return;
    }
    // Acima de tudo (inclusive modais e menus): chamado no fim do quadro, depois das janelas.
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Tooltip,
        egui::Id::unique("focus_ring"),
    ));
    let inner = rect.expand(FOCUS_RING_GAP);
    painter.rect_stroke(
        inner.expand(FOCUS_RING_WIDTH),
        CornerRadius::from(FOCUS_RING_RADIUS + FOCUS_RING_WIDTH),
        Stroke::new(FOCUS_RING_WIDTH, FOCUS_RING_OUTER.gamma_multiply(t)),
        egui::StrokeKind::Inside,
    );
    painter.rect_stroke(
        inner,
        CornerRadius::from(FOCUS_RING_RADIUS),
        Stroke::new(FOCUS_RING_WIDTH, Color32::WHITE.gamma_multiply(t)),
        egui::StrokeKind::Inside,
    );
}
