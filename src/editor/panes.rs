//! Aparência da tecla no inspetor: cor, nome na tecla, ícone ou imagem e os dois estados.
//! O que a tecla faz fica em `gestures.rs`.
use super::widgets;
use crate::config::schema::*;
use crate::editor::action_ui::{action_editor, PaneCtx};
use crate::editor::theme::Palette;
use crate::editor::tokens::space;
use crate::strings::t;
use eframe::egui;
const COLOR_GAP: f32 = 8.0;
const SLIDER_MIN_WIDTH: f32 = 100.0;
/// Tamanhos de fonte do rótulo, em px.
const FONT_SIZE_RANGE: std::ops::RangeInclusive<f32> = 8.0..=48.0;
/// Folga para a borda da caixa do valor.
const SLIDER_SLACK: f32 = 4.0;

/// Estica a trilha do próximo slider até a borda do painel (a padrão tem só 100 px).
/// `widest` é o maior valor que a caixa à direita mostra: um espaço fixo não servia para toda
/// fonte, e a sobra empurrava o painel inteiro para fora da borda.
pub(super) fn fill_slider_width(ui: &mut egui::Ui, widest: &str) {
    let font = egui::TextStyle::Button.resolve(ui.style());
    let text = ui
        .painter()
        .layout_no_wrap(widest.to_string(), font, egui::Color32::WHITE)
        .size()
        .x;
    let spacing = ui.spacing();
    let value_box = (text + 2.0 * spacing.button_padding.x).max(spacing.interact_size.x);
    let track = ui.available_width() - value_box - spacing.item_spacing.x - SLIDER_SLACK;
    ui.spacing_mut().slider_width = track.max(SLIDER_MIN_WIDTH);
}

/// Extensões de imagem aceitas para a tecla. PNG e JPG são usados como estão; SVG e ICO viram PNG
/// na pasta de ícones (o desenho da tecla só lê PNG e JPG).
pub(crate) const IMAGE_EXTENSIONS: [&str; 5] = ["png", "jpg", "jpeg", "svg", "ico"];

fn pick_icon() -> Option<String> {
    rfd::FileDialog::new()
        .add_filter(t("Imagem (PNG, JPG, SVG, ICO)"), &IMAGE_EXTENSIONS)
        .pick_file()
        .and_then(|p| import_image(&p))
}

/// Caminho da imagem a gravar na tecla, convertendo SVG e ICO para PNG; `None` se não for imagem.
pub(crate) fn import_image(path: &std::path::Path) -> Option<String> {
    let ext = path.extension()?.to_str()?.to_ascii_lowercase();
    if !IMAGE_EXTENSIONS.contains(&ext.as_str()) {
        return None;
    }
    if matches!(ext.as_str(), "png" | "jpg" | "jpeg") {
        return Some(path.display().to_string());
    }
    let bytes = std::fs::read(path).ok()?;
    crate::platform::save_icon(&path.display().to_string(), &bytes)
}

/// Aparência inicial do estado "ligado": a mesma, com o fundo mais claro.
fn lit_variant(a: &ButtonAppearance) -> ButtonAppearance {
    let bg = a.background;
    let mut lit = a.clone();
    lit.background = RGBAColor {
        r: bg.r.saturating_add(80),
        g: bg.g.saturating_add(80),
        b: bg.b.saturating_add(80),
        a: bg.a,
    };
    lit
}

fn color_picker(ui: &mut egui::Ui, label: &str, c: &mut RGBAColor) -> bool {
    let mut changed = false;
    let label_id = ui.label(t(label)).id;
    let mut rgb = [c.r, c.g, c.b];
    let button = ui.color_edit_button_srgb(&mut rgb).labelled_by(label_id);
    // O valor falado é a cor em hexadecimal: quem não vê a amostra sabe qual está escolhida.
    let hex = format!("#{:02X}{:02X}{:02X}", rgb[0], rgb[1], rgb[2]);
    button
        .ctx
        .accesskit_node_builder(button.id, |node| node.set_value(hex));
    if button.changed() {
        (c.r, c.g, c.b) = (rgb[0], rgb[1], rgb[2]);
        changed = true;
    }
    changed
}

/// Nome escrito na tecla: liga e desliga; onde ele fica e o tamanho só com ele à mostra (o texto
/// se edita no topo do inspetor).
fn label_section(ui: &mut egui::Ui, b: &mut ButtonConfig, pal: &Palette) -> bool {
    let show = &mut b.appearance.show_text;
    let mut changed = widgets::checkbox(ui, show, t("Mostrar o nome na tecla")).changed();
    if !b.appearance.show_text {
        return changed;
    }
    let positions = [
        (TextPosition::Top, "Topo"),
        (TextPosition::Middle, "Meio"),
        (TextPosition::Bottom, "Base"),
    ];
    // `Auto` aparece como a posição que ele produz (base com ícone, meio sem).
    let has_icon = b.appearance.icon.is_some() || b.appearance.icon_path.is_some();
    let shown = match b.appearance.text_position {
        TextPosition::Auto if has_icon => TextPosition::Bottom,
        TextPosition::Auto => TextPosition::Middle,
        other => other,
    };
    let width =
        (ui.available_width() - 6.0 - 2.0 * (positions.len() - 1) as f32) / positions.len() as f32;
    widgets::segmented(ui, pal, |ui| {
        for (position, name) in positions {
            if widgets::radio_segment(ui, name, shown == position, width, pal).clicked() {
                b.appearance.text_position = position;
                changed = true;
            }
        }
    });
    changed | font_size(ui, b, pal)
}

/// Uma cor só à vista, a do fundo; a do ícone e do texto fica em "Ícone e imagem".
fn color_section(ui: &mut egui::Ui, b: &mut ButtonConfig) -> bool {
    let ap = &mut b.appearance;
    let mut changed = ui
        .horizontal(|ui| color_picker(ui, "Cor da tecla", &mut ap.background))
        .inner;
    changed |= widgets::checkbox(ui, &mut ap.gradient, t("Fundo em degradê")).changed();
    changed
}

fn image_section(ui: &mut egui::Ui, b: &mut ButtonConfig, pal: &Palette) -> bool {
    let mut changed = false;
    widgets::section(ui, "Imagem", pal);
    let path = b.appearance.icon_path.clone().unwrap_or_default();
    ui.horizontal(|ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if !path.is_empty() {
                let kind = widgets::ButtonKind::Ghost;
                let clear = widgets::button(ui, Some("eraser"), "Limpar", kind, true, 0.0, pal);
                // O nome falado contém o texto visível (WCAG 2.5.3) e diz o que será limpo.
                clear.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::Role::Button, true, t("Limpar imagem"))
                });
                if clear.clicked() {
                    b.appearance.icon_path = None;
                    changed = true;
                }
            }
            let kind = widgets::ButtonKind::Secondary;
            if widgets::button(ui, Some("image"), "Escolher", kind, true, 0.0, pal).clicked() {
                if let Some(p) = pick_icon() {
                    b.appearance.icon_path = Some(p);
                    b.appearance.icon = None;
                    changed = true;
                }
            }
            // Os botões primeiro: o nome do arquivo (o caminho inteiro fica na dica) corta no que
            // sobra, em vez de empurrá-los para fora do painel.
            let name = std::path::Path::new(&path).file_name();
            let shown = match name {
                Some(name) => egui::RichText::new(name.to_string_lossy()).color(pal.fg),
                None => egui::RichText::new(t("Nenhuma")).color(pal.muted),
            };
            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                let label = ui.add(egui::Label::new(shown).truncate());
                if !path.is_empty() {
                    label.on_hover_text(&path);
                }
            });
        });
    });
    changed
}

fn font_size(ui: &mut egui::Ui, b: &mut ButtonConfig, pal: &Palette) -> bool {
    let label = widgets::section(ui, "Tamanho da fonte", pal);
    widgets::slider_bar(ui, &mut b.appearance.font_size, FONT_SIZE_RANGE)
        .labelled_by(label)
        .changed()
}

/// O que a tecla mostra hoje, para o título da seção recolhida: a imagem ou o ícone.
fn picture_summary(ap: &ButtonAppearance) -> Option<String> {
    if let Some(path) = ap.icon_path.as_ref().filter(|p| !p.is_empty()) {
        let name = std::path::Path::new(path).file_name()?;
        return Some(name.to_string_lossy().into_owned());
    }
    ap.icon.as_deref().map(super::icon_picker::display_name)
}

/// Cor e nome à vista; a grade de ícones e os dois estados, que tomam o painel, recolhidos.
pub(super) fn appearance_pane(
    ui: &mut egui::Ui,
    cx: &PaneCtx,
    b: &mut ButtonConfig,
    rec: &mut Option<&'static str>,
) -> bool {
    let pal = cx.pal;
    let mut changed = color_section(ui, b);
    changed |= label_section(ui, b, pal);
    ui.add_space(space::SM);
    let summary = picture_summary(&b.appearance);
    widgets::fold(
        ui,
        "fold-picture",
        "Ícone e imagem",
        summary,
        false,
        pal,
        |ui| {
            let ap = &mut b.appearance;
            changed |= ui
                .horizontal(|ui| color_picker(ui, "Cor do ícone e do texto", &mut ap.text_color))
                .inner;
            changed |= super::icon_picker::icon_section(ui, ap, "normal", pal, cx.accent);
            changed |= image_section(ui, b, pal);
        },
    );
    let on = b.toggled_appearance.is_some();
    let state = on.then(|| t("ligado").to_string());
    widgets::fold(ui, "fold-states", "Dois estados", state, on, pal, |ui| {
        changed |= states_body(ui, cx, b, rec);
    });
    changed
}

/// Tecla de dois estados: cada toque troca entre o normal e o ligado; o ligado tem aparência
/// própria (rótulo, cores, ícone) e, se quiser, outra ação no segundo toque.
fn states_body(
    ui: &mut egui::Ui,
    cx: &PaneCtx,
    b: &mut ButtonConfig,
    rec: &mut Option<&'static str>,
) -> bool {
    let pal = cx.pal;
    let mut changed = false;
    let mut has_toggle = b.toggled_appearance.is_some();
    if widgets::checkbox(
        ui,
        &mut has_toggle,
        t("Cada toque alterna entre normal e ligado"),
    )
    .changed()
    {
        b.toggled_appearance = has_toggle.then(|| lit_variant(&b.appearance));
        if !has_toggle {
            b.toggled_action = None;
        }
        b.toggle_state = false;
        changed = true;
    }
    let Some(lit) = b.toggled_appearance.as_mut() else {
        return changed;
    };
    changed |= widgets::checkbox(
        ui,
        &mut b.toggle_state,
        t("Mostrar o estado ligado na prévia"),
    )
    .changed();
    let label = widgets::section(ui, "Nome ligado", pal);
    changed |= widgets::text_area(ui, &mut lit.text, "", pal, 1)
        .labelled_by(label)
        .changed();
    ui.horizontal(|ui| {
        changed |= color_picker(ui, "Fundo", &mut lit.background);
        ui.add_space(COLOR_GAP);
        changed |= color_picker(ui, "Texto", &mut lit.text_color);
    });
    changed |= super::icon_picker::icon_section(ui, lit, "lit", pal, cx.accent);
    widgets::section(ui, "Segundo toque", pal);
    let mut other = b.toggled_action.is_some();
    if widgets::checkbox(ui, &mut other, t("Fazer outra ação ao desligar")).changed() {
        b.toggled_action = other.then_some(ButtonAction::None);
        changed = true;
    }
    if let Some(a) = b.toggled_action.as_mut() {
        changed |= action_editor(ui, cx, "tact", a, rec);
    }
    changed
}
