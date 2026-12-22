//! Botões, pílulas, segmentos e linhas de menu.
use super::*;

const PILL_ACTIVE_TINT: f32 = 0.22;
const ICON_BUTTON: f32 = 32.0;
const ICON_GLYPH: f32 = 17.0;
/// Quanto o ícone em repouso puxa do texto apagado rumo ao texto (0 = apagado, 1 = texto).
const ICON_IDLE_INK: f32 = 0.55;
const PRESSED_TINT: f32 = 0.14;
const DISABLED_ALPHA: f32 = 0.6;
const BUTTON_HEIGHT: f32 = 32.0;
const BUTTON_PAD_X: f32 = 14.0;
const BUTTON_ICON: f32 = 16.0;
const BUTTON_SHEEN_ALPHA: u8 = 40;
const DANGER_HOVER_ALPHA: f32 = 0.14;
const BRAND_MARK: f32 = 26.0;
const BRAND_GLYPH: f32 = 16.0;
const BRAND_SHEEN_ALPHA: u8 = 22;
/// O botão afunda este tanto (px) enquanto pressionado: retorno tátil sem mudar o layout.
const PRESS_INSET: f32 = 0.75;
const MENU_ROW: f32 = 30.0;
const SEGMENT_ON_TINT: f32 = 0.07;
const MENU_ICON: f32 = 15.0;
const MENU_PAD_X: f32 = 8.0;
const SEGMENT_RADIUS: f32 = 7.0;

/// Opção selecionável arredondada. A ativa leva contorno e véu na cor de destaque, e o texto
/// continua na cor normal: o preenchimento sólido é reservado à ação primária da tela ("Testar").
/// Expõe o estado ativo aos leitores de tela (`selected`), que cor sozinha não transmite.
pub fn pill(ui: &mut Ui, text: &str, active: bool, accent: Color32, pal: &Palette) -> Response {
    let text = crate::strings::t(text);
    let ink = crate::editor::theme::ink(accent, pal);
    let (fg, fill, stroke) = if active {
        (
            pal.fg,
            ink.gamma_multiply(PILL_ACTIVE_TINT),
            Stroke::new(1.5_f32, ink),
        )
    } else {
        (
            pal.muted,
            Color32::TRANSPARENT,
            Stroke::new(1.0_f32, pal.control),
        )
    };
    let r = ui.add(
        egui::Button::new(RichText::new(text).size(text::BODY - 1.0).color(fg))
            .fill(fill)
            .stroke(stroke)
            .selected(active)
            .corner_radius(CornerRadius::from(radius::PILL))
            .min_size(vec2(0.0, TARGET_MIN)),
    );
    if !active {
        hover_veil(ui, &r, radius::PILL, pal);
    }
    r.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, active, text));
    r
}

/// Botão quadrado só com ícone (desfazer, copiar...). `name` é o texto falado e a dica.
/// Em repouso o ícone fica um tom abaixo do texto; ao apontar ganha a cor cheia e uma superfície.
pub fn icon_button(ui: &mut Ui, icon: &str, name: &str, enabled: bool, pal: &Palette) -> Response {
    let idle = crate::editor::theme::mix(pal.muted, pal.fg, ICON_IDLE_INK);
    icon_button_inked(ui, icon, name, enabled, (idle, pal.fg), pal)
}

/// Como `icon_button`, com a cor do ícone escolhida (ex.: vermelho para excluir).
pub fn icon_button_tinted(
    ui: &mut Ui,
    icon: &str,
    name: &str,
    enabled: bool,
    ink: Color32,
    pal: &Palette,
) -> Response {
    icon_button_inked(ui, icon, name, enabled, (ink, ink), pal)
}

fn icon_button_inked(
    ui: &mut Ui,
    icon: &str,
    name: &str,
    enabled: bool,
    (idle, hot_ink): (Color32, Color32),
    pal: &Palette,
) -> Response {
    let name = crate::strings::t(name);
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(vec2(ICON_BUTTON, ICON_BUTTON), sense);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, name));
    let hot = enabled && (resp.hovered() || resp.has_focus());
    let pressed = enabled && resp.is_pointer_button_down_on();
    let t = ease(ui.ctx(), resp.id.with("hot"), hot, motion::FAST);
    let round = CornerRadius::from(radius::CONTROL);
    if pressed {
        let fill = crate::editor::theme::mix(pal.raise, pal.fg, PRESSED_TINT);
        ui.painter()
            .rect_filled(rect.shrink(PRESS_INSET), round, fill);
    } else if t > 0.0 {
        let fill = crate::editor::theme::mix(pal.raise, pal.fg, HOVER_TINT);
        ui.painter()
            .rect_filled(rect, round, blend(Color32::TRANSPARENT, fill, t));
    }
    let color = if enabled {
        blend(idle, hot_ink, t)
    } else {
        pal.muted.gamma_multiply(DISABLED_ALPHA)
    };
    ui_icon(ui.painter(), rect.center(), ICON_GLYPH, icon, color);
    let resp = resp.on_hover_text(name);
    if enabled {
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        resp
    }
}

/// Peso visual de um botão de texto.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ButtonKind {
    /// Preenchimento sólido no destaque: a única ação principal da área.
    Primary,
    /// Contorno discreto, fundo transparente.
    Secondary,
    /// Sem contorno: ações de menu e de barra.
    Ghost,
}

/// Botão de texto do editor, com ícone Lucide opcional à esquerda. Desenhado à mão para ter
/// repouso, hover, pressionado e desligado distintos (o `egui::Button` com `fill` fixo não muda
/// ao apontar). `min_width` 0 = só o necessário para o conteúdo.
pub fn button(
    ui: &mut Ui,
    icon: Option<&str>,
    label: &str,
    kind: ButtonKind,
    enabled: bool,
    min_width: f32,
    pal: &Palette,
) -> Response {
    use crate::editor::theme::{mix, readable_on};
    let label = crate::strings::t(label);
    let font = FontId::proportional(text::BODY);
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), font, Color32::PLACEHOLDER);
    let icon_w = if icon.is_some() {
        BUTTON_ICON + space::SM
    } else {
        0.0
    };
    let content = icon_w + galley.size().x;
    let width = (content + BUTTON_PAD_X * 2.0).max(min_width);
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(vec2(width, BUTTON_HEIGHT), sense);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, label));
    if !ui.is_rect_visible(rect) {
        return resp;
    }
    let hot = enabled && (resp.hovered() || resp.has_focus());
    let pressed = enabled && resp.is_pointer_button_down_on();
    // Hover entra e sai com transição; o pressionado é imediato (a mão precisa sentir o clique).
    let t = ease(ui.ctx(), resp.id.with("hot"), hot, motion::FAST);
    let accent = ui.visuals().selection.bg_fill;
    let round = CornerRadius::from(radius::CONTROL);
    let (fill, ink, stroke) = match (kind, enabled) {
        (_, false) => (pal.field, pal.muted, Stroke::new(1.0_f32, pal.line)),
        (ButtonKind::Primary, true) => {
            let fill = if pressed {
                mix(accent, Color32::BLACK, PRESSED_TINT)
            } else {
                mix(accent, Color32::WHITE, HOVER_TINT * t)
            };
            (fill, readable_on(fill), Stroke::NONE)
        }
        (ButtonKind::Secondary | ButtonKind::Ghost, true) => {
            let rest = if kind == ButtonKind::Secondary {
                pal.raise
            } else {
                Color32::TRANSPARENT
            };
            let fill = if pressed {
                mix(pal.raise, pal.fg, PRESSED_TINT)
            } else {
                blend(rest, mix(pal.raise, pal.fg, HOVER_TINT), t)
            };
            let stroke = if kind == ButtonKind::Secondary {
                Stroke::new(1.0_f32, mix(pal.control, pal.fg, HOVER_TINT * t))
            } else {
                Stroke::NONE
            };
            (fill, pal.fg, stroke)
        }
    };
    let p = ui.painter();
    let body = if pressed {
        rect.shrink(PRESS_INSET)
    } else {
        rect
    };
    if kind == ButtonKind::Primary && enabled {
        let shadow = egui::epaint::Shadow {
            offset: [0, if pressed { 1 } else { 2 }],
            blur: 10,
            spread: 0,
            color: accent.gamma_multiply(0.28 + 0.17 * t),
        };
        p.add(shadow.as_shape(body, round));
    }
    p.rect(body, round, fill, stroke, egui::StrokeKind::Inside);
    if kind == ButtonKind::Primary && enabled {
        // Filete claro no alto: dá volume sem gradiente.
        let top = Rect::from_min_max(rect.min, pos2(rect.max.x, rect.min.y + 1.0))
            .shrink2(vec2(radius::CONTROL, 0.0));
        p.rect_filled(
            top,
            CornerRadius::ZERO,
            Color32::from_white_alpha(BUTTON_SHEEN_ALPHA),
        );
    }
    let start = rect.center().x - content / 2.0;
    if let Some(name) = icon {
        ui_icon(
            p,
            pos2(start + BUTTON_ICON / 2.0, rect.center().y),
            BUTTON_ICON,
            name,
            ink,
        );
    }
    let text_pos = pos2(start + icon_w, rect.center().y - galley.size().y / 2.0);
    p.galley(text_pos, galley, ink);
    if enabled {
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        resp
    }
}

/// Respiro lateral de um item de largura fixa.
const SEGMENT_PAD_X: f32 = 2.0;

/// Item de controle segmentado (abas do inspetor, páginas): o ativo ganha uma superfície elevada
/// com filete. `width` 0 = só o necessário para o texto.
pub fn segment(ui: &mut Ui, text: &str, on: bool, width: f32, pal: &Palette) -> Response {
    let text = crate::strings::t(text);
    let label = RichText::new(text).size(text::BODY - 1.0);
    let label = if on {
        label.color(pal.fg).strong()
    } else {
        label.color(pal.muted)
    };
    let (fill, stroke) = if on {
        (
            crate::editor::theme::mix(pal.raise, pal.fg, SEGMENT_ON_TINT),
            Stroke::new(
                1.0_f32,
                crate::editor::theme::mix(pal.line, pal.fg, SEGMENT_ON_TINT),
            ),
        )
    } else {
        (Color32::TRANSPARENT, Stroke::NONE)
    };
    let button = egui::Button::new(label)
        .fill(fill)
        .stroke(stroke)
        .corner_radius(CornerRadius::from(SEGMENT_RADIUS))
        .min_size(vec2(width, TARGET_MIN + 2.0));
    let r = if width > 0.0 {
        // Largura já decidida por quem chama: o respiro padrão a estouraria com uma fonte larga.
        ui.scope(|ui| {
            ui.spacing_mut().button_padding.x = SEGMENT_PAD_X;
            ui.add(button.truncate())
        })
        .inner
    } else {
        ui.add(button)
    };
    if !on {
        hover_veil(ui, &r, SEGMENT_RADIUS, pal);
    }
    r.widget_info(|| egui::WidgetInfo::selected(egui::Role::Tab, true, on, text));
    r.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Como `segment`, para escolher uma opção entre várias (posição do rótulo): o leitor de tela o
/// anuncia como botão de opção, não como aba.
pub fn radio_segment(ui: &mut Ui, text: &str, on: bool, width: f32, pal: &Palette) -> Response {
    let r = segment(ui, text, on, width, pal);
    let name = crate::strings::t(text);
    r.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, on, name));
    r
}

/// Linha de menu (menus suspensos e de contexto): ícone Lucide, rótulo e atalho alinhado à
/// direita, ocupando a largura do menu. `danger` pinta ícone e texto na cor de erro.
pub fn menu_entry(
    ui: &mut Ui,
    icon: Option<&str>,
    label: &str,
    shortcut: &str,
    enabled: bool,
    danger: bool,
    pal: &Palette,
) -> Response {
    use crate::editor::theme::mix;
    let label = crate::strings::t(label);
    let ink = match (enabled, danger) {
        (false, _) => pal.muted.gamma_multiply(DISABLED_ALPHA),
        (true, true) => {
            crate::editor::theme::ensure_contrast(pal.bad, pal.raise, TEXT_MIN_CONTRAST)
        }
        (true, false) => pal.fg,
    };
    let font = FontId::proportional(text::BODY);
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), font.clone(), Color32::PLACEHOLDER);
    let keys = (!shortcut.is_empty()).then(|| {
        ui.painter().layout_no_wrap(
            shortcut.to_string(),
            FontId::proportional(text::CAPTION),
            Color32::PLACEHOLDER,
        )
    });
    let keys_w = keys.as_ref().map_or(0.0, |k| k.size().x + space::XL);
    let content = MENU_ICON + space::MD + galley.size().x + keys_w + MENU_PAD_X * 2.0;
    let width = content.max(ui.available_width());
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(vec2(width, MENU_ROW), sense);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::MenuItem, enabled, label));
    if !shortcut.is_empty() {
        // O atalho também é falado ("Copiar, Ctrl+C"), não só desenhado em cinza à direita.
        resp.ctx.accesskit_node_builder(resp.id, |node| {
            node.set_keyboard_shortcut(shortcut.to_string());
        });
    }
    let hot = enabled && (resp.hovered() || resp.has_focus());
    let t = ease(ui.ctx(), resp.id.with("hot"), hot, motion::FAST);
    let p = ui.painter();
    if t > 0.0 {
        let fill = if danger {
            pal.bad.gamma_multiply(DANGER_HOVER_ALPHA)
        } else {
            mix(pal.raise, pal.fg, HOVER_TINT)
        };
        let fill = blend(Color32::TRANSPARENT, fill, t);
        p.rect_filled(rect, CornerRadius::from(SEGMENT_RADIUS), fill);
    }
    let mut x = rect.left() + MENU_PAD_X;
    if let Some(name) = icon {
        let icon_ink = if danger || hot {
            ink
        } else {
            mix(pal.muted, pal.fg, ICON_IDLE_INK)
        };
        let icon_ink = if enabled { icon_ink } else { ink };
        ui_icon(
            p,
            pos2(x + MENU_ICON / 2.0, rect.center().y),
            MENU_ICON,
            name,
            icon_ink,
        );
    }
    x += MENU_ICON + space::MD;
    p.galley(
        pos2(x, rect.center().y - galley.size().y / 2.0),
        galley,
        ink,
    );
    if let Some(k) = keys {
        let at = pos2(
            rect.right() - MENU_PAD_X - k.size().x,
            rect.center().y - k.size().y / 2.0,
        );
        p.galley(at, k, pal.muted);
    }
    if enabled {
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        resp
    }
}

/// Moldura dos segmentos: um trilho rebaixado com cantos arredondados.
pub fn segmented<R>(ui: &mut Ui, pal: &Palette, add: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::NONE
        .fill(pal.field)
        .stroke(Stroke::new(1.0_f32, pal.line))
        .corner_radius(CornerRadius::from(SEGMENT_RADIUS + 3.0))
        .inner_margin(egui::Margin::same(3))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            ui.horizontal(add).inner
        })
        .inner
}

/// Marca do Keyforge na barra do topo: quadrado arredondado no destaque com o teclado Lucide.
pub fn brand_mark(ui: &mut Ui, accent: Color32) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(BRAND_MARK, BRAND_MARK), Sense::hover());
    let p = ui.painter();
    let round = CornerRadius::from(radius::CONTROL);
    p.add(
        egui::epaint::Shadow {
            offset: [0, 2],
            blur: 12,
            spread: 0,
            color: accent.gamma_multiply(0.35),
        }
        .as_shape(rect, round),
    );
    p.rect_filled(rect, round, accent);
    let top = Rect::from_min_max(rect.min, pos2(rect.max.x, rect.center().y));
    let r = radius::CONTROL as u8;
    p.rect_filled(
        top,
        CornerRadius {
            nw: r,
            ne: r,
            sw: 0,
            se: 0,
        },
        Color32::from_white_alpha(BRAND_SHEEN_ALPHA),
    );
    let ink = crate::editor::theme::readable_on(accent);
    ui_icon(p, rect.center(), BRAND_GLYPH, "keyboard", ink);
    resp
}
