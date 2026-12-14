//! Campos: texto, número, cor, faixa, lista e caixa de seleção.
use super::*;

/// Halo de foco dos campos: anel na cor de destaque por dentro e uma auréola difusa por fora.
const FIELD_FOCUS_STROKE: f32 = 1.5;
const FIELD_HALO_WIDTH: f32 = 3.0;
const FIELD_HALO_ALPHA: f32 = 0.28;
/// A caixa marcada cresce de 70% a 100% ao marcar (com o preenchimento surgindo junto).
const CHECK_POP_FROM: f32 = 0.7;
const CHECK_BOX: f32 = 18.0;
const CHECK_RADIUS: f32 = 5.0;
const CHECK_GLYPH: f32 = 14.0;
const SWATCH_HOVER_GROW: f32 = 1.5;
const SWATCH_RING_GAP: f32 = 3.0;

/// Foco de campo de texto: anel na cor de destaque com auréola, no lugar do filete branco/preto
/// que o egui usa (cor de `selection.stroke`). Registra o campo para o anel de teclado não
/// desenhar um segundo contorno em volta dele.
fn field_focus(ui: &Ui, resp: &Response, pal: &Palette) {
    let focused = resp.has_focus();
    if focused {
        ui.ctx()
            .data_mut(|d| d.insert_temp(egui::Id::unique(TEXT_FOCUS_KEY), Some(resp.id)));
    }
    let t = ease(ui.ctx(), resp.id.with("focus"), focused, motion::FAST);
    if t <= 0.0 {
        return;
    }
    let ink = crate::editor::theme::ink(ui.visuals().selection.bg_fill, pal);
    let round = ui.visuals().widgets.inactive.corner_radius;
    let p = ui.painter();
    p.rect_stroke(
        resp.rect.expand(FIELD_HALO_WIDTH / 2.0),
        CornerRadius::from(radius::CONTROL + FIELD_HALO_WIDTH / 2.0),
        Stroke::new(FIELD_HALO_WIDTH, ink.gamma_multiply(FIELD_HALO_ALPHA * t)),
        egui::StrokeKind::Middle,
    );
    p.rect_stroke(
        resp.rect,
        round,
        Stroke::new(FIELD_FOCUS_STROKE, blend(pal.control, ink, t)),
        egui::StrokeKind::Inside,
    );
}

/// Amostra de cor clicável; a escolhida ganha um anel afastado, e o mouse em cima a destaca.
pub fn swatch(
    ui: &mut Ui,
    size: f32,
    radius: f32,
    fill: Color32,
    selected: bool,
    ring: Color32,
    name: &str,
) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(size, size), egui::Sense::click());
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, selected, name));
    let t = ease(ui.ctx(), resp.id.with("hot"), resp.hovered(), motion::FAST);
    let body = rect.expand(SWATCH_HOVER_GROW * t);
    let p = ui.painter();
    p.rect_filled(body, CornerRadius::from(radius), fill);
    p.rect_stroke(
        body,
        CornerRadius::from(radius),
        Stroke::new(1.0_f32, Color32::from_white_alpha(28)),
        egui::StrokeKind::Inside,
    );
    let on = ease(ui.ctx(), resp.id.with("on"), selected, motion::BASE);
    if on > 0.0 {
        p.rect_stroke(
            rect.expand(SWATCH_RING_GAP),
            CornerRadius::from(radius + SWATCH_RING_GAP),
            Stroke::new(2.0_f32, ring.gamma_multiply(on)),
            egui::StrokeKind::Inside,
        );
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Campo de busca: lupa à esquerda, dica apagada e o nome falado igual à dica.
pub fn search_field(ui: &mut Ui, query: &mut String, hint_text: &str, pal: &Palette) -> Response {
    const ICON: f32 = 14.0;
    const LEFT_PAD: i8 = 26;
    let resp = ui.add(
        egui::TextEdit::singleline(query)
            .hint_text(hint(hint_text, pal))
            .margin(egui::Margin {
                left: LEFT_PAD,
                right: 6,
                top: 4,
                bottom: 4,
            })
            .desired_width(ui.available_width()),
    );
    // No egui 0.37 o retângulo da resposta é o campo inteiro, com a margem: a lupa vai no meio dela.
    let center = pos2(
        resp.rect.left() + f32::from(LEFT_PAD) / 2.0 + 1.0,
        resp.rect.center().y,
    );
    field_focus(ui, &resp, pal);
    // A lupa acende junto com o campo focado.
    let lens = if resp.has_focus() { pal.fg } else { pal.muted };
    ui_icon(ui.painter(), center, ICON, "search", lens);
    name(&resp, hint_text);
    resp
}

/// Campo de texto padrão: altura `TARGET_MIN`, borda visível, raio `radius::CONTROL`.
/// O texto do placeholder é em `pal.muted` para não se confundir com valor digitado.
/// Quando `password` é true, oculta os caracteres (campo de senha).
pub fn text_field(
    ui: &mut Ui,
    text: &mut String,
    hint: &str,
    pal: &Palette,
    password: bool,
) -> Response {
    let mut edit = egui::TextEdit::singleline(text)
        .hint_text(crate::strings::t(hint))
        .text_color(pal.fg)
        .margin(egui::Margin::symmetric(space::SM as i8, space::XS as i8))
        .desired_width(ui.available_width());
    if password {
        edit = edit.password(true);
    }
    let resp = ui.add(edit);
    field_focus(ui, &resp, pal);
    resp
}

/// Campo de texto com largura fixa (útil para modais e painéis estreitos).
pub fn text_field_width(
    ui: &mut Ui,
    text: &mut String,
    hint: &str,
    pal: &Palette,
    password: bool,
    width: f32,
) -> Response {
    let mut edit = egui::TextEdit::singleline(text)
        .hint_text(crate::strings::t(hint))
        .text_color(pal.fg)
        .margin(egui::Margin::symmetric(space::SM as i8, space::XS as i8))
        .desired_width(width);
    if password {
        edit = edit.password(true);
    }
    let resp = ui.add(edit);
    field_focus(ui, &resp, pal);
    resp
}

/// Campo de texto de várias linhas: altura flexível, borda visível, raio `radius::CONTROL`.
pub fn text_area(ui: &mut Ui, text: &mut String, hint: &str, pal: &Palette, rows: u32) -> Response {
    let edit = egui::TextEdit::multiline(text)
        .hint_text(crate::strings::t(hint))
        .text_color(pal.fg)
        .margin(egui::Margin::symmetric(space::SM as i8, space::XS as i8))
        .desired_rows(rows as usize)
        .desired_width(ui.available_width());
    let resp = ui.add(edit);
    field_focus(ui, &resp, pal);
    resp
}

/// Campo numérico (u64): edição como string, validação, devolve `true` se mudou.
pub fn numeric_field(ui: &mut Ui, value: &mut u64, hint: &str, pal: &Palette, width: f32) -> bool {
    let mut s = value.to_string();
    let resp = ui.add(
        egui::TextEdit::singleline(&mut s)
            .hint_text(crate::strings::t(hint))
            .text_color(pal.fg)
            .margin(egui::Margin::symmetric(space::SM as i8, space::XS as i8))
            .desired_width(width),
    );
    field_focus(ui, &resp, pal);
    // Sem rótulo ao lado ligado a ele, a dica é o único nome que o leitor de tela teria.
    if !hint.is_empty() {
        name(&resp, hint);
    }
    if resp.changed() {
        if let Ok(v) = s.parse::<u64>() {
            *value = v;
            return true;
        }
    }
    false
}

/// Slider padrão: faixa do mínimo ao máximo, sufixo opcional.
pub fn slider(
    ui: &mut Ui,
    value: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    suffix: &str,
) -> Response {
    let s = egui::Slider::new(value, range);
    let s = if suffix.is_empty() {
        s
    } else {
        s.suffix(suffix)
    };
    ui.add(s)
}

/// Combo box padrão: seleção única com seta, raio `radius::CONTROL`. `id` distingue combos na
/// mesma área (sem ele, dois combos sem rótulo dividiriam o mesmo estado de aberto/fechado).
/// `name` é o que o seletor escolhe ("Perfil", "Apagar a tela sem uso"): o leitor de tela diz
/// o nome e o valor ("Perfil, Padrão, caixa de seleção"), não só o valor solto.
pub fn combo_box(
    ui: &mut Ui,
    id: &str,
    name: &str,
    selected: &mut String,
    options: &[&str],
    _pal: &Palette,
) -> Response {
    let selected_label = selected.clone();
    let shown = if selected_label.is_empty() {
        crate::strings::t("(escolha)").to_string()
    } else {
        selected_label.clone()
    };
    let before = selected.clone();
    let mut resp = egui::ComboBox::from_id_salt(id)
        .selected_text(&shown)
        .show_ui(ui, |ui| {
            for opt in options {
                let on = selected.as_str() == *opt;
                let item = ui.selectable_value(selected, opt.to_string(), crate::strings::t(opt));
                let opt = crate::strings::t(opt).to_string();
                item.widget_info(|| {
                    egui::WidgetInfo::selected(egui::Role::ListBoxOption, true, on, &opt)
                });
            }
        })
        .response;
    if *selected != before {
        resp.mark_changed();
    }
    let name = crate::strings::t(name).to_string();
    resp.widget_info(|| {
        let mut info = egui::WidgetInfo::labeled(egui::Role::ComboBox, true, name.clone());
        info.current_text_value = Some(shown.clone());
        info
    });
    resp
}

/// Caixa de seleção (checkbox): quadrado com borda de controle; marcada, preenchida no destaque
/// com o "check" do Lucide. Todo o rótulo é clicável e o alvo nunca fica abaixo de `TARGET_MIN`.
pub fn checkbox(ui: &mut Ui, checked: &mut bool, label: &str) -> Response {
    let label = crate::strings::t(label);
    let visuals = ui.visuals().clone();
    let accent = visuals.selection.bg_fill;
    let font = FontId::proportional(text::BODY);
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), font, Color32::PLACEHOLDER);
    let width = CHECK_BOX + space::SM + 2.0 + galley.size().x;
    let (rect, mut resp) =
        ui.allocate_exact_size(vec2(width, TARGET_MIN.max(galley.size().y)), Sense::click());
    if resp.clicked() {
        *checked = !*checked;
        resp.mark_changed();
    }
    let on = *checked;
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, true, on, label));
    let hot = resp.hovered() || resp.has_focus();
    let box_rect = Rect::from_center_size(
        pos2(rect.left() + CHECK_BOX / 2.0, rect.center().y),
        vec2(CHECK_BOX, CHECK_BOX),
    );
    let p = ui.painter();
    let round = CornerRadius::from(CHECK_RADIUS);
    // Marcar faz a caixa "saltar": o preenchimento cresce do centro e o check surge junto.
    let t = ease(ui.ctx(), resp.id.with("on"), on, motion::BASE);
    if t < 1.0 {
        let stroke = if hot {
            visuals.widgets.hovered.bg_stroke
        } else {
            visuals.widgets.inactive.bg_stroke
        };
        p.rect(
            box_rect,
            round,
            visuals.extreme_bg_color,
            stroke,
            egui::StrokeKind::Inside,
        );
    }
    if t > 0.0 {
        let fill = if hot {
            crate::editor::theme::mix(accent, Color32::WHITE, HOVER_TINT)
        } else {
            accent
        };
        let scale = CHECK_POP_FROM + (1.0 - CHECK_POP_FROM) * t;
        let body = Rect::from_center_size(box_rect.center(), box_rect.size() * scale);
        p.rect_filled(body, round, fill.gamma_multiply(t));
        let ink = crate::editor::theme::readable_on(fill);
        ui_icon(
            p,
            box_rect.center(),
            CHECK_GLYPH,
            "lucide:check",
            ink.gamma_multiply(t),
        );
    }
    let text_color = visuals.override_text_color.unwrap_or(visuals.text_color());
    let text_pos = pos2(
        box_rect.right() + space::SM + 2.0,
        rect.center().y - galley.size().y / 2.0,
    );
    p.galley(text_pos, galley, text_color);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}
