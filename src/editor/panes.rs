//! Painéis do inspetor (Aparência, Ação, Alternar) e o editor de ações.
use super::{c32, library, widgets};
use crate::config::schema::*;
use crate::editor::action_ui::{action_editor, launch_advanced, PaneCtx, MAIN_ACTION_ID};
use crate::editor::picker::{app_buttons, AppPicker};
use crate::editor::theme::Palette;
use crate::strings::t;
use eframe::egui::{self, vec2, Color32};
const SWATCH_SIZE: f32 = 26.0;
const SWATCH_RADIUS: f32 = 8.0;
const SWATCH_GAP: f32 = 8.0;
const SLIDER_MIN_WIDTH: f32 = 100.0;
/// Tamanhos de fonte do rótulo, em px.
const FONT_SIZE_RANGE: std::ops::RangeInclusive<f32> = 8.0..=48.0;
/// Tempo entre os toques de um clique duplo recém-ligado (o toque simples espera esse tempo).
const DOUBLE_TAP_WINDOW_MS: u64 = 300;
/// Folga para a borda da caixa do valor.
const SLIDER_SLACK: f32 = 4.0;

/// Estica a trilha do próximo slider até a borda do painel (a padrão tem só 100 px).
/// `widest` é o maior valor que a caixa à direita mostra: um espaço fixo não servia para toda
/// fonte, e a sobra empurrava o painel inteiro para fora da borda.
fn fill_slider_width(ui: &mut egui::Ui, widest: &str) {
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

/// Nome falado de cada cor de `library::SWATCHES`, na mesma ordem ("#9A4A78" não diz nada a quem
/// ouve a tela).
const SWATCH_NAMES: [&str; 7] = [
    "Magenta", "Azul", "Verde", "Âmbar", "Violeta", "Grafite", "Preto",
];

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

/// Rótulo (até 3 linhas, Enter quebra); onde ele fica e o tamanho só com ele à mostra.
fn label_section(ui: &mut egui::Ui, b: &mut ButtonConfig, pal: &Palette) -> bool {
    let mut changed = false;
    let label = widgets::section(ui, "Rótulo", pal);
    changed |= widgets::text_area(
        ui,
        &mut b.appearance.text,
        "Texto na tecla (ex.: Mudo). Enter quebra a linha",
        pal,
        1,
    )
    .labelled_by(label)
    .changed();
    changed |= widgets::checkbox(ui, &mut b.appearance.show_text, t("Mostrar rótulo")).changed();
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

fn color_section(ui: &mut egui::Ui, b: &mut ButtonConfig, pal: &Palette) -> bool {
    let mut changed = false;
    widgets::section(ui, "Cor do botão", pal);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(SWATCH_GAP, SWATCH_GAP);
        for (sw, swatch_name) in library::SWATCHES.iter().zip(SWATCH_NAMES) {
            let color = RGBAColor {
                r: sw[0],
                g: sw[1],
                b: sw[2],
                a: 255,
            };
            let on = b.appearance.background == color;
            let swatch = widgets::swatch(
                ui,
                SWATCH_SIZE,
                SWATCH_RADIUS,
                c32(color),
                on,
                pal.fg,
                t(swatch_name),
            )
            .on_hover_text(t(swatch_name));
            if swatch.clicked() {
                b.appearance.background = color;
                changed = true;
            }
        }
    });
    ui.horizontal(|ui| {
        changed |= color_picker(ui, "Outra", &mut b.appearance.background);
        ui.add_space(SWATCH_GAP);
        changed |= color_picker(ui, "Texto", &mut b.appearance.text_color);
    });
    changed |= widgets::checkbox(ui, &mut b.appearance.gradient, t("Fundo em degradê")).changed();
    changed
}

fn image_section(ui: &mut egui::Ui, b: &mut ButtonConfig, pal: &Palette) -> bool {
    let mut changed = false;
    widgets::section(ui, "Imagem", pal);
    let path = b.appearance.icon_path.clone().unwrap_or_default();
    ui.horizontal(|ui| {
        // O nome do arquivo, não o caminho inteiro (que fica na dica): o campo cabe no painel.
        let shown = std::path::Path::new(&path)
            .file_name()
            .map(|n| n.to_string_lossy().into_owned());
        match shown {
            Some(name) => {
                ui.label(egui::RichText::new(name).color(pal.fg))
                    .on_hover_text(&path);
            }
            None => {
                ui.label(egui::RichText::new(t("Nenhuma")).color(pal.muted));
            }
        }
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

pub fn appearance_pane(
    ui: &mut egui::Ui,
    b: &mut ButtonConfig,
    pal: &Palette,
    accent: Color32,
) -> bool {
    // Três blocos: o que a tecla diz (rótulo e tamanho), a cor, e o desenho (ícone ou imagem).
    let mut changed = label_section(ui, b, pal);
    widgets::divider(ui, pal);
    changed |= color_section(ui, b, pal);
    widgets::divider(ui, pal);
    changed |= super::icon_picker::icon_section(ui, &mut b.appearance, "normal", pal, accent);
    changed |= image_section(ui, b, pal);
    changed
}

pub fn action_pane(
    ui: &mut egui::Ui,
    cx: &PaneCtx,
    b: &mut ButtonConfig,
    rec: &mut Option<&'static str>,
    picker: &mut AppPicker,
    open_page: &mut Option<u64>,
) -> bool {
    let pal = cx.pal;
    widgets::section(ui, "Ao tocar", pal);
    let before = b.action.clone();
    let mut changed = action_editor(ui, cx, MAIN_ACTION_ID, &mut b.action, rec);
    if b.action != before {
        super::favicon::action_changed(b, &before);
    }
    // Ir até a página (ou pasta) de destino para montar as teclas dela.
    if let ButtonAction::SwitchPage { page } = b.action {
        let kind = widgets::ButtonKind::Secondary;
        if cx.targets.has_page(page)
            && widgets::button(
                ui,
                Some("lucide:arrow-right"),
                "Abrir esta página",
                kind,
                true,
                0.0,
                pal,
            )
            .clicked()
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
    // Ação principal em cima; os comportamentos extras (segurar, clique duplo, dois estados)
    // recolhidos em "Mais", que no título diz só os que estão ligados.
    widgets::divider(ui, pal);
    let extras = [
        ("Ao segurar", b.long_press_action.is_some()),
        ("Clique duplo", b.double_tap_action.is_some()),
        ("Dois estados", b.toggled_appearance.is_some()),
    ];
    let on: Vec<&str> = extras.iter().filter(|e| e.1).map(|e| t(e.0)).collect();
    let summary = (!on.is_empty()).then(|| on.join(", "));
    widgets::fold(
        ui,
        "fold-more",
        "Mais",
        summary,
        !on.is_empty(),
        pal,
        |ui| {
            changed |= extras_body(ui, cx, b, rec);
        },
    );
    changed
}

/// Corpo de "Mais": uma seção recolhível para cada comportamento extra, como antes.
fn extras_body(
    ui: &mut egui::Ui,
    cx: &PaneCtx,
    b: &mut ButtonConfig,
    rec: &mut Option<&'static str>,
) -> bool {
    let pal = cx.pal;
    let mut changed = false;
    let long = b.long_press_action.as_ref().map(|a| {
        super::summary::action_summary(a, cx.targets).unwrap_or_else(|| t("sem ação").into())
    });
    let on = b.long_press_action.is_some();
    widgets::fold(
        ui,
        "fold-long",
        "Ao segurar",
        long.or_else(|| Some(t("desligado").into())),
        on,
        pal,
        |ui| {
            let mut has_long = b.long_press_action.is_some();
            if widgets::checkbox(ui, &mut has_long, t("Fazer outra ação ao segurar")).changed() {
                b.long_press_action = has_long.then_some(ButtonAction::None);
                changed = true;
            }
            if let Some(a) = b.long_press_action.as_mut() {
                changed |= action_editor(ui, cx, "lact", a, rec);
                // O tempo só importa com uma ação ao segurar: fica junto dela.
                let label = widgets::section(ui, "Segurar a partir de", pal);
                fill_slider_width(ui, "2000 ms");
                let mut threshold = b.long_press_threshold_ms as f32;
                changed |= widgets::slider(ui, &mut threshold, 100.0..=2000.0, " ms")
                    .labelled_by(label)
                    .changed();
                b.long_press_threshold_ms = threshold as u64;
            }
        },
    );
    let double = b.double_tap_action.as_ref().map(|a| {
        super::summary::action_summary(a, cx.targets).unwrap_or_else(|| t("sem ação").into())
    });
    let on = double.is_some();
    let state = double.or_else(|| Some(t("desligado").into()));
    widgets::fold(ui, "fold-double", "Clique duplo", state, on, pal, |ui| {
        changed |= double_tap_body(ui, cx, b, rec);
    });
    let on = b.toggled_appearance.is_some();
    let state = on
        .then(|| t("ligado").to_string())
        .or_else(|| Some(t("desligado").into()));
    widgets::fold(ui, "fold-states", "Dois estados", state, on, pal, |ui| {
        changed |= states_body(ui, cx, b, rec);
    });
    changed
}

/// Clique duplo: a ação e a janela entre os dois toques.
fn double_tap_body(
    ui: &mut egui::Ui,
    cx: &PaneCtx,
    b: &mut ButtonConfig,
    rec: &mut Option<&'static str>,
) -> bool {
    let mut changed = false;
    let mut has_double = b.double_tap_action.is_some();
    if widgets::checkbox(ui, &mut has_double, t("Fazer outra ação no clique duplo")).changed() {
        b.double_tap_action = has_double.then_some(ButtonAction::None);
        b.double_tap_window_ms = DOUBLE_TAP_WINDOW_MS;
        changed = true;
    }
    let Some(a) = b.double_tap_action.as_mut() else {
        return changed;
    };
    changed |= action_editor(ui, cx, "dact", a, rec);
    let label = widgets::section(ui, "Tempo entre os toques", cx.pal);
    fill_slider_width(ui, "1000 ms");
    let mut window = b.double_tap_window_ms as f32;
    changed |= widgets::slider(ui, &mut window, 150.0..=1000.0, " ms")
        .labelled_by(label)
        .changed();
    b.double_tap_window_ms = window as u64;
    let hint =
        "O toque simples desta tecla espera esse tempo antes de agir, para saber se vem o segundo.";
    ui.label(widgets::hint(t(hint), cx.pal));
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
    let label = widgets::section(ui, "Rótulo ligado", pal);
    changed |= widgets::text_area(ui, &mut lit.text, "", pal, 1)
        .labelled_by(label)
        .changed();
    ui.horizontal(|ui| {
        changed |= color_picker(ui, "Fundo", &mut lit.background);
        ui.add_space(SWATCH_GAP);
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
