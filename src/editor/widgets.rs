//! Peças de desenho da interface. Aqui ficam só as animações e misturas de cor que elas dividem;
//! cada família de componente tem o seu arquivo em `widgets/`.
use crate::editor::theme::Palette;
use crate::editor::tokens::{
    elevation, motion, radius, space, text, TARGET_MIN, TEXT_MIN_CONTRAST,
};
use eframe::egui::{
    self, pos2, vec2, Align2, Color32, CornerRadius, FontId, Painter, Pos2, Rect, Response,
    RichText, Sense, Stroke, Ui,
};

mod a11y;
mod buttons;
mod fields;
mod focus;
mod icons;
mod keys;
mod layout;
mod modal;

pub use a11y::*;
pub use buttons::*;
pub use fields::*;
pub use focus::*;
pub use icons::*;
pub use keys::*;
pub use layout::*;
pub use modal::*;

/// Superfície de hover/pressionado: um passo da superfície elevada rumo ao texto.
const HOVER_TINT: f32 = 0.08;
/// Véu de hover sobre controles cujo fundo é fixo (pílula, segmento): tinta do texto, bem leve.
const HOVER_VEIL: f32 = 0.07;

fn lighten(c: Color32, amount: u8) -> Color32 {
    Color32::from_rgb(
        c.r().saturating_add(amount),
        c.g().saturating_add(amount),
        c.b().saturating_add(amount),
    )
}

/// Progresso (0 a 1) de um estado do controle, animado: hover, foco, marcado. O egui pede os
/// quadros extras sozinho enquanto a transição corre. Com "Reduzir movimento" (`theme::apply`
/// zera `animation_time`) o estado muda na hora.
fn ease(ctx: &egui::Context, id: egui::Id, on: bool, secs: f32) -> f32 {
    let still = ctx.global_style().animation_time <= 0.0;
    ctx.animate_bool_with_time(id, on, if still { 0.0 } else { secs })
}

/// Mistura que preserva a transparência (o `theme::mix` devolve sempre opaco): serve para surgir
/// um fundo a partir do nada.
fn blend(a: Color32, b: Color32, t: f32) -> Color32 {
    a.lerp_to_gamma(b, t.clamp(0.0, 1.0))
}

/// Véu de hover para controles com fundo fixo (o `egui::Button` com `fill` não muda ao apontar):
/// surge e some com transição, sem cobrir o texto.
fn hover_veil(ui: &Ui, resp: &Response, round: f32, pal: &Palette) {
    let t = ease(ui.ctx(), resp.id.with("veil"), resp.hovered(), motion::FAST);
    if t > 0.0 {
        ui.painter().rect_filled(
            resp.rect,
            CornerRadius::from(round),
            pal.fg.gamma_multiply(HOVER_VEIL * t),
        );
    }
}
