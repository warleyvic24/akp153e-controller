//! Teclas do aparelho no palco: com imagem, só com cor ou vazias.
use super::*;

const KEY_RADIUS: f32 = radius::KEY;
const KEY_NUMBER_ALPHA: u8 = 130; // 4,5:1 sobre o preto da tecla
const KEY_NUMBER_MIN_WIDTH: f32 = 56.0;
const KEY_NUMBER_OFFSET: egui::Vec2 = egui::Vec2::new(7.0, 5.0);
const KEY_NUMBER_PLATE_PAD: f32 = 3.0;
const KEY_NUMBER_PLATE_ALPHA: u8 = 190;
const KEY_SELECTED_STROKE: f32 = 2.5;
const KEY_HOVER_STROKE: f32 = 1.5;
const PROBLEM_BADGE_RADIUS: f32 = 8.0;
const PROBLEM_BADGE_INSET: f32 = 4.0;
const EMPTY_RIM_ALPHA: u8 = 14;
const EMPTY_CORNERS_HOT: f32 = 0.9;
/// Brilho do "+" de uma tecla vazia em repouso (contraste ainda acima de 3:1 sobre o preto).
pub(crate) const EMPTY_PLUS_IDLE: f32 = 0.55;
const EMPTY_HINT_OFFSET: f32 = 20.0;
const SHINE_ALPHA: u8 = 5; // pré-multiplicado: soma poucos níveis de cor (from_white_alpha clareia demais)
const MIN_LABEL_WIDTH: f32 = 60.0;
const HUD_CORNER: f32 = 8.0;
const EMPTY_HINT_MIN_WIDTH: f32 = 96.0; // a dica em 12 px não cabe em teclas menores
const GLOW_LAYERS: [(f32, f32, f32); 3] = [(7.0, 5.0, 0.10), (4.5, 3.5, 0.22), (2.0, 2.0, 0.40)];

/// O que uma tecla do aparelho mostra (fundo, ícone vetorial e rótulo).
pub struct KeyView<'a> {
    /// Número da tecla no aparelho; `None` na miniatura do inspetor (o título já diz qual é).
    pub number: Option<usize>,
    pub bg: Color32,
    pub icon: Option<&'a str>,
    pub label: &'a str,
    pub text: Color32,
    pub off: bool,
    pub tex: Option<egui::TextureId>,
    /// A tecla precisa de ajuste para funcionar (ver `checks::button_problem`).
    pub problem: bool,
    /// Se deve mostrar o rótulo de texto na tecla.
    pub show_text: bool,
}

/// Halo neon: contornos translúcidos sobrepostos (o egui não tem blur).
pub fn glow(p: &Painter, rect: Rect, round: f32, color: Color32) {
    for (grow, width, strength) in GLOW_LAYERS {
        p.rect_stroke(
            rect.expand(grow),
            CornerRadius::from(round + grow),
            Stroke::new(width, color.gamma_multiply(strength)),
            egui::StrokeKind::Inside,
        );
    }
}

/// Cantos em "L" no estilo HUD.
fn hud_corners(p: &Painter, rect: Rect, color: Color32) {
    let (r, l) = (rect.shrink(5.0), HUD_CORNER);
    let stroke = Stroke::new(1.2_f32, color);
    for (corner, dx, dy) in [
        (r.left_top(), 1.0, 1.0),
        (r.right_top(), -1.0, 1.0),
        (r.left_bottom(), 1.0, -1.0),
        (r.right_bottom(), -1.0, -1.0),
    ] {
        p.line_segment([corner, corner + vec2(dx * l, 0.0)], stroke);
        p.line_segment([corner, corner + vec2(0.0, dy * l)], stroke);
    }
}

/// Desenha uma tecla do aparelho (tela acesa com brilho no alto, ou vazia).
pub fn paint_key(
    p: &Painter,
    rect: Rect,
    k: &KeyView,
    hovered: bool,
    selected: bool,
    pal: &Palette,
    accent: Color32,
) {
    // Teclas do palco (com número) entram e saem de hover/seleção com transição; a miniatura do
    // inspetor não tem estado a animar.
    let (hot, sel) = match k.number {
        Some(n) => {
            let id = egui::Id::unique(("kf-key", n));
            (
                ease(p.ctx(), id.with("hot"), hovered, motion::FAST),
                ease(p.ctx(), id.with("sel"), selected, motion::BASE),
            )
        }
        None => (f32::from(u8::from(hovered)), f32::from(u8::from(selected))),
    };
    if k.off {
        paint_empty_key(p, rect, (hot, sel), pal, accent);
    } else if let Some(tex) = k.tex {
        paint_image_key(p, rect, tex, hot, accent);
    } else {
        paint_plain_key(p, rect, k, hot);
    }
    // Numa tecla configurada o número cobriria o desenho: só aparece ao apontar, sobre uma
    // plaqueta escura (o inspetor já diz o número da selecionada).
    let number = k.number.filter(|_| k.off || hovered);
    if let Some(number) = number.filter(|_| rect.width() >= KEY_NUMBER_MIN_WIDTH) {
        let font = FontId::monospace(text::CAPTION);
        let galley = p.layout_no_wrap(
            number.to_string(),
            font,
            Color32::from_white_alpha(KEY_NUMBER_ALPHA),
        );
        let at = rect.min + KEY_NUMBER_OFFSET;
        if !k.off {
            let plate = Rect::from_min_size(at, galley.size()).expand(KEY_NUMBER_PLATE_PAD);
            p.rect_filled(
                plate,
                CornerRadius::from(KEY_NUMBER_PLATE_PAD),
                Color32::from_black_alpha(KEY_NUMBER_PLATE_ALPHA),
            );
        }
        p.galley(at, galley, Color32::WHITE);
    }
    if !k.off && k.tex.is_none() {
        paint_key_content(p, rect, k);
    }
    if sel > 0.0 {
        let accent = accent.gamma_multiply(sel);
        glow(p, rect, KEY_RADIUS, accent);
        p.rect_stroke(
            rect,
            CornerRadius::from(KEY_RADIUS),
            Stroke::new(KEY_SELECTED_STROKE, accent),
            egui::StrokeKind::Inside,
        );
    }
    if k.problem {
        paint_problem_badge(p, rect, pal);
    }
}

/// Selo "!" no canto superior direito: a tecla não vai funcionar como está.
fn paint_problem_badge(p: &Painter, rect: Rect, pal: &Palette) {
    let offset = PROBLEM_BADGE_INSET + PROBLEM_BADGE_RADIUS;
    let center = pos2(rect.right() - offset, rect.top() + offset);
    p.circle_filled(center, PROBLEM_BADGE_RADIUS, pal.bad);
    p.text(
        center,
        Align2::CENTER_CENTER,
        "!",
        FontId::proportional(text::CAPTION),
        crate::editor::theme::readable_on(pal.bad),
    );
}

/// Tecla sem ação: fundo preto, cantos HUD e o "+" que convida a configurá-la.
/// `(hot, sel)`: progresso animado de hover e de seleção (0 a 1).
fn paint_empty_key(
    p: &Painter,
    rect: Rect,
    (hot, sel): (f32, f32),
    pal: &Palette,
    accent: Color32,
) {
    let round = CornerRadius::from(KEY_RADIUS);
    p.rect_filled(rect, round, pal.keyoff);
    let rim = Stroke::new(1.0_f32, Color32::from_white_alpha(EMPTY_RIM_ALPHA));
    p.rect_stroke(rect, round, rim, egui::StrokeKind::Inside);
    // Com 15 teclas vazias, cantos e "+" acesos em todas viram ruído: em repouso só o "+",
    // mais baixo (ainda acima de 3:1 sobre o preto); os cantos surgem ao passar o mouse.
    let lit = hot.max(sel);
    if lit > 0.0 {
        hud_corners(p, rect, accent.gamma_multiply(EMPTY_CORNERS_HOT * lit));
    }
    let idle = pal.device_fg.gamma_multiply(EMPTY_PLUS_IDLE);
    let plus = blend(idle, accent, lit);
    let plus_font = FontId::monospace(text::DISPLAY);
    p.text(rect.center(), Align2::CENTER_CENTER, "+", plus_font, plus);
    if sel >= 1.0 && rect.width() >= EMPTY_HINT_MIN_WIDTH {
        p.text(
            rect.center() + vec2(0.0, EMPTY_HINT_OFFSET),
            Align2::CENTER_CENTER,
            crate::strings::t("Arraste uma ação"),
            FontId::proportional(text::CAPTION),
            pal.device_fg,
        );
    }
}

/// Tecla com a imagem exata que vai ao aparelho (renderizada em textura).
fn paint_image_key(p: &Painter, rect: Rect, tex: egui::TextureId, hot: f32, accent: Color32) {
    let round = CornerRadius::from(KEY_RADIUS);
    let mut shape = egui::epaint::RectShape::filled(rect, round, Color32::WHITE);
    shape = shape.with_texture(tex, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)));
    p.add(shape);
    if hot > 0.0 {
        let stroke = Stroke::new(KEY_HOVER_STROKE, accent.gamma_multiply(0.7 * hot));
        p.rect_stroke(rect, round, stroke, egui::StrokeKind::Inside);
    }
}

/// Tecla só com cor de fundo (sem textura): clareia ao passar o mouse e leva um brilho no alto.
fn paint_plain_key(p: &Painter, rect: Rect, k: &KeyView, hot: f32) {
    let fill = blend(k.bg, lighten(k.bg, 16), hot);
    p.rect_filled(rect, CornerRadius::from(KEY_RADIUS), fill);
    let top = Rect::from_min_max(rect.min, pos2(rect.max.x, rect.center().y));
    let r = KEY_RADIUS as u8;
    let shine = CornerRadius {
        nw: r,
        ne: r,
        sw: 0,
        se: 0,
    };
    let a = SHINE_ALPHA;
    p.rect_filled(top, shine, Color32::from_rgba_premultiplied(a, a, a, a));
}

fn paint_key_content(p: &Painter, rect: Rect, k: &KeyView) {
    let (cx, has_label) = (rect.center().x, !k.label.is_empty() && k.show_text);
    let icon = k
        .icon
        .filter(|n| !crate::graphics::icons::strokes(n).is_empty());
    if let Some(name) = icon {
        let size = rect.width() * 0.34;
        let cy = if has_label {
            rect.center().y - size * 0.18
        } else {
            rect.center().y
        };
        paint_icon(p, pos2(cx, cy), size, name, k.text);
    }
    if has_label && rect.width() >= MIN_LABEL_WIDTH {
        let font = FontId::proportional((rect.width() * 0.13).clamp(10.0, 13.0));
        let (pos, anchor) = if icon.is_some() {
            (pos2(cx, rect.max.y - 8.0), Align2::CENTER_BOTTOM)
        } else {
            (rect.center(), Align2::CENTER_CENTER)
        };
        p.with_clip_rect(rect)
            .text(pos, anchor, k.label, font, k.text);
    }
}
