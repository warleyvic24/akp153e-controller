//! Painel do botão selecionado (inspetor), ações rápidas, banner offline e janela de apps instalados.
use super::{checks, is_blank, key_view, summary, theme, tokens, widgets, App};
use crate::config::schema::*;
use crate::editor::action_ui::{PaneCtx, Targets};
use crate::editor::gestures::{gesture_bar, gesture_pane, Gesture};
use crate::editor::panes::appearance_pane;
use crate::editor::picker::apply_app;
use crate::editor::theme::Palette;
use crate::platform::apps;
use crate::service::runtime;
use crate::strings::{t, tf};
use eframe::egui::{self, vec2, Color32, CornerRadius, Frame, Margin, RichText, Sense, Stroke};
use std::time::Duration;

const APP_ROW_HEIGHT: f32 = 36.0;
const APP_BADGE: f32 = 24.0;
const APP_ROW_HOVER_TINT: f32 = 0.10;
const INSPECTOR_MARGIN: f32 = 14.0;
const PREVIEW_KEY: f32 = 64.0;
const MORE_MENU_WIDTH: f32 = 180.0;
const LIVE_UNTESTABLE: &str = "Esta tecla só mostra informação; não há o que testar";

/// Título do inspetor: o rótulo (numa linha só); sem ele, um nome curto do que a tecla faz (o
/// programa, a tecla de mídia, o atalho). `None` quando não há nada a dizer (o cabeçalho mostra
/// um marcador apagado, não um nome).
pub(crate) fn key_title(b: &ButtonConfig) -> Option<String> {
    let text = b
        .appearance
        .text
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if !text.is_empty() {
        return Some(text);
    }
    match &b.action {
        ButtonAction::LaunchApp { path, .. } => summary::program_name(path),
        ButtonAction::MediaKey { key } => {
            Some(t(crate::editor::action_ui::media_label(key)).to_string())
        }
        ButtonAction::Hotkey { keys } if !keys.is_empty() => Some(summary::chord(keys)),
        ButtonAction::OpenMixer => Some(t("Mixer").to_string()),
        ButtonAction::Clock => Some(t("Relógio").to_string()),
        ButtonAction::Monitor { metric } => {
            Some(t(super::monitor_ui::metric_label(*metric)).to_string())
        }
        ButtonAction::PlaySound { path } => summary::sound_name(path),
        ButtonAction::Obs { command, target } if target.is_empty() => {
            Some(t(super::obs_ui::command_label(*command)).to_string())
        }
        ButtonAction::Obs { target, .. } => Some(target.clone()),
        ButtonAction::Brightness { delta } if *delta >= 0 => Some(t("Brilho +").to_string()),
        ButtonAction::Brightness { .. } => Some(t("Brilho −").to_string()),
        ButtonAction::NextPage => Some(t("Próxima página").to_string()),
        ButtonAction::PreviousPage => Some(t("Página anterior").to_string()),
        _ => None,
    }
}

/// Linha da lista de apps: ícone (ou a inicial colorida enquanto ele não chega), nome e o
/// caminho ao passar o mouse.
fn app_row(
    ui: &mut egui::Ui,
    app: &apps::InstalledApp,
    icon: Option<egui::TextureId>,
    pal: &Palette,
) -> egui::Response {
    let size = vec2(ui.available_width(), APP_ROW_HEIGHT);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, app.name.as_str()));
    let p = ui.painter();
    if resp.hovered() {
        let tint = theme::mix(pal.raise, pal.fg, APP_ROW_HOVER_TINT);
        p.rect_filled(rect, CornerRadius::from(tokens::radius::CONTROL), tint);
    }
    let seed: usize = app.name.bytes().map(usize::from).sum();
    let [r, g, b] = theme::ACCENTS[seed % theme::ACCENTS.len()].1;
    let badge_color = Color32::from_rgb(r, g, b);
    let center = egui::pos2(
        rect.left() + tokens::space::SM + APP_BADGE / 2.0,
        rect.center().y,
    );
    if let Some(tex) = icon {
        let r = egui::Rect::from_center_size(center, vec2(APP_BADGE, APP_BADGE));
        let uv = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
        p.image(tex, r, uv, Color32::WHITE);
    } else {
        paint_initial(p, center, app, badge_color);
    }
    let name_at = egui::pos2(
        center.x + APP_BADGE / 2.0 + tokens::space::SM,
        rect.center().y,
    );
    p.with_clip_rect(rect).text(
        name_at,
        egui::Align2::LEFT_CENTER,
        &app.name,
        egui::FontId::proportional(tokens::text::BODY),
        pal.fg,
    );
    resp.on_hover_text(&app.target)
}

fn paint_initial(
    p: &egui::Painter,
    center: egui::Pos2,
    app: &apps::InstalledApp,
    badge_color: Color32,
) {
    p.circle_filled(center, APP_BADGE / 2.0, badge_color);
    let initial = app
        .name
        .chars()
        .next()
        .unwrap_or('?')
        .to_uppercase()
        .to_string();
    p.text(
        center,
        egui::Align2::CENTER_CENTER,
        initial,
        egui::FontId::proportional(tokens::text::BODY),
        theme::readable_on(badge_color),
    );
}

/// Lista rolável dos apps que casam com a busca; devolve o app clicado, se houver.
fn app_list(
    ui: &mut egui::Ui,
    list: &[apps::InstalledApp],
    query: &str,
    icons: &mut super::app_icons::AppIcons,
    pal: &Palette,
) -> Option<apps::InstalledApp> {
    let q = query.to_lowercase();
    let mut chosen = None;
    widgets::scroll_area(ui, pal, |ui| {
        let mut shown = 0;
        for app in list
            .iter()
            .filter(|a| q.is_empty() || a.name.to_lowercase().contains(&q))
        {
            shown += 1;
            // Só as linhas visíveis pedem o ícone (a lista pode ter centenas de apps).
            let visible = ui.is_rect_visible(egui::Rect::from_min_size(
                ui.cursor().min,
                vec2(ui.available_width(), APP_ROW_HEIGHT),
            ));
            let icon = visible.then(|| icons.get(ui.ctx(), app)).flatten();
            if app_row(ui, app, icon, pal).clicked() {
                chosen = Some(app.clone());
            }
        }
        if shown == 0 {
            let msg = if list.is_empty() {
                t(crate::editor::picker::NO_APPS_FOUND).to_string()
            } else {
                tf("Nada encontrado para “{}”.", &[&query])
            };
            ui.label(RichText::new(msg).color(pal.muted));
        }
    });
    chosen
}

/// Item de menu com o atalho à direita.
fn menu_item(
    ui: &mut egui::Ui,
    label: &str,
    shortcut: &str,
    enabled: bool,
    pal: &Palette,
) -> egui::Response {
    let icon = match label {
        "Copiar" => Some("copy"),
        "Colar" => Some("paste"),
        _ => None,
    };
    widgets::menu_entry(ui, icon, label, shortcut, enabled, false, pal)
}

/// Id da janela da lista de apps (o título muda com o idioma).
pub(crate) const APP_PICKER_ID: &str = "app-picker";
const PICKER_WIDTH: f32 = 420.0;

impl App {
    pub(crate) fn app_picker(&mut self, ctx: &egui::Context, g: &mut runtime::Shared) {
        self.picker.poll();
        self.favicons.poll(&g.cfg, &self.picker.jobs.tx);
        self.apply_finished_icons(g);
        if !self.picker.open {
            return;
        }
        let mut open = true;
        let pal = theme::palette(g.cfg.ui.theme);
        let mut chosen: Option<apps::InstalledApp> = None;
        let ((), close) = widgets::modal(
            ctx,
            APP_PICKER_ID,
            t("Escolha um app"),
            PICKER_WIDTH,
            &pal,
            |ui| {
                let search = widgets::search_field(ui, &mut self.picker.query, "Buscar app", &pal);
                if std::mem::take(&mut self.picker.focus_search) {
                    search.request_focus();
                }
                ui.add_space(tokens::space::SM);
                let Some(list) = &self.picker.apps else {
                    ui.label(t("Procurando programas instalados…"));
                    return;
                };
                chosen = app_list(ui, list, &self.picker.query, &mut self.app_icons, &pal);
            },
        );
        if close {
            open = false;
        }
        if let Some(app) = chosen {
            widgets::modal_closed(ctx, APP_PICKER_ID);
            let at = self.picker.at;
            if let Some(b) = g.cfg.page_mut().buttons.get_mut(at.2) {
                apply_app(b, &app, at, &self.picker.jobs);
            }
            self.touch();
            open = false;
        }
        self.picker.open = open;
    }

    /// Linha do topo: o número da tecla e, à direita, "Testar" e o menu da tecla.
    fn quick_actions(
        &mut self,
        ui: &mut egui::Ui,
        g: &mut runtime::Shared,
        untestable: Option<&'static str>,
        pal: &Palette,
    ) {
        let sel = self.selected;
        ui.horizontal(|ui| {
            let number = RichText::new(tf("Tecla {}", &[&(sel + 1)]))
                .size(tokens::text::CAPTION)
                .color(pal.muted);
            ui.label(number);
            // À direita, desenhados ao contrário pelo layout.
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                // Copiar, colar e limpar num menu com nome e atalho: o limpar (destrutivo) sai de
                // perto do "Testar", e os ícones soltos deixam de ser adivinhação.
                let more = widgets::icon_button(ui, "more", "Mais ações da tecla", true, pal);
                egui::Popup::menu(&more).show(|ui| {
                    ui.set_min_width(MORE_MENU_WIDTH);
                    if menu_item(ui, "Copiar", "Ctrl+C", true, pal).clicked() {
                        self.copy_key(ui.ctx(), g, sel);
                    }
                    let can_paste = self.clipboard.is_some();
                    if menu_item(ui, "Colar", "Ctrl+V", can_paste, pal).clicked() {
                        self.paste_key(g, sel);
                    }
                    ui.separator();
                    let clear = widgets::menu_entry(
                        ui,
                        Some("eraser"),
                        "Limpar tecla",
                        "Del",
                        true,
                        true,
                        pal,
                    );
                    if clear.clicked() {
                        self.clear_key(g, sel);
                    }
                });
                // Sem o que testar, o botão fica desligado, e a dica diz por quê.
                let kind = widgets::ButtonKind::Ghost;
                let enabled = untestable.is_none();
                let test = widgets::button(ui, Some("play"), "Testar", kind, enabled, 0.0, pal);
                let test = test.on_hover_text(match untestable {
                    Some(why) => t(why).to_string(),
                    None => t("Executa a ação agora").to_string(),
                });
                if test.clicked() && untestable.is_none() {
                    self.test_key(g, sel);
                }
            });
        });
    }

    fn test_key(&mut self, g: &mut runtime::Shared, sel: usize) {
        let brightness = g.cfg.ui.brightness;
        runtime::trigger(g, &self.tx, &self.exec, sel, Duration::ZERO, false);
        // O brilho é do aparelho: muda aqui e vai a ele pelo salvamento (o "reload" do serviço).
        if g.cfg.ui.brightness != brightness {
            self.touch();
        }
        let msg = tf("Tecla {} testada", &[&(sel + 1)]);
        self.toasts.push(msg, None);
    }

    fn copy_key(&mut self, ctx: &egui::Context, g: &runtime::Shared, sel: usize) {
        self.clipboard = g.cfg.page().buttons.get(sel).cloned();
        // O Windows só entrega Ctrl+V ao app se a área de transferência tiver texto; por isso vai
        // um texto curto. A tecla em si fica só na cópia interna: URLs com token não vazam.
        let name = self
            .clipboard
            .as_ref()
            .map_or("", |b| b.appearance.text.as_str());
        ctx.copy_text(
            format!("AKP153E #{} {name}", sel + 1)
                .trim_end()
                .to_string(),
        );
        let msg = tf("Tecla {} copiada", &[&(sel + 1)]);
        self.toasts.push(msg, None);
    }

    /// Atalhos sobre a tecla selecionada: Del limpa, Ctrl+C copia, Ctrl+V cola. Ficam desligados
    /// enquanto grava um atalho ou há uma janela aberta. O Del é sempre verificado (mesmo com um
    /// campo de texto focado, egui consome o Delete para apagar caractere e o consume_key não
    /// retorna true, então não apaga a tecla por engano).
    pub(crate) fn key_shortcuts(&mut self, ctx: &egui::Context, g: &mut runtime::Shared) {
        let busy = self.recording.is_some() || self.picker.open || self.settings_open;
        if busy {
            return;
        }

        // Del é sempre verificado; se um campo de texto estiver focado, egui consome o Delete
        // primeiro e o consume_key não retorna true, portanto não limpamos a tecla por engano.
        let clear = ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Delete));

        // Copiar/colar só quando nenhum widget quer o teclado (não há campo de texto focado).
        let (copy, paste) = if ctx.egui_wants_keyboard_input() {
            (false, false)
        } else {
            ctx.input_mut(|i| {
                let copy = i.events.iter().any(|e| matches!(e, egui::Event::Copy));
                let paste = i.events.iter().any(|e| matches!(e, egui::Event::Paste(_)));
                (copy, paste)
            })
        };

        let sel = self.selected.min(g.cfg.page().buttons.len() - 1);
        if !ctx.egui_wants_keyboard_input() {
            self.move_key_shortcut(ctx, g, sel);
        }
        if copy {
            self.copy_key(ctx, g, sel);
        } else if paste {
            self.paste_key(g, sel);
        } else if clear && !is_blank(&g.cfg.page().buttons[sel]) {
            self.clear_key(g, sel);
        }
    }

    /// Atalhos de navegação que valem em todo o editor (WCAG 2.1.1, tudo pelo teclado): Ctrl+F vai à
    /// busca de ações, Ctrl+, abre as Preferências, F6 volta à tecla selecionada e Ctrl+1 a
    /// Ctrl+3 trocam o gesto do inspetor (tocar, segurar, dois toques).
    pub(crate) fn global_shortcuts(&mut self, ctx: &egui::Context) {
        if self.recording.is_some() || self.picker.open || self.settings_open {
            return;
        }
        let (ctrl, none) = (egui::Modifiers::CTRL, egui::Modifiers::NONE);
        let (find, prefs, to_key, gesture) = ctx.input_mut(|i| {
            (
                i.consume_key(ctrl, egui::Key::F),
                i.consume_key(ctrl, egui::Key::Comma),
                i.consume_key(none, egui::Key::F6),
                [
                    (egui::Key::Num1, Gesture::Tap),
                    (egui::Key::Num2, Gesture::Hold),
                    (egui::Key::Num3, Gesture::Double),
                ]
                .into_iter()
                .find_map(|(key, gesture)| i.consume_key(ctrl, key).then_some(gesture)),
            )
        });
        if find {
            self.focus_search = true;
            // Janela estreita: a biblioteca só aparece no lugar do inspetor.
            self.library_open = true;
        }
        if prefs {
            self.open_settings();
        }
        if to_key {
            self.focus_key = true;
        }
        if let Some(gesture) = gesture {
            self.gesture = gesture;
        }
    }

    /// Alt+setas: troca a tecla selecionada com a vizinha naquela direção. É a alternativa de
    /// teclado ao arrastar uma tecla sobre outra (WCAG 2.5.7).
    fn move_key_shortcut(&mut self, ctx: &egui::Context, g: &mut runtime::Shared, sel: usize) {
        let alt = egui::Modifiers::ALT;
        let dir = ctx.input_mut(|i| {
            [
                (egui::Key::ArrowLeft, vec2(-1.0, 0.0)),
                (egui::Key::ArrowRight, vec2(1.0, 0.0)),
                (egui::Key::ArrowUp, vec2(0.0, -1.0)),
                (egui::Key::ArrowDown, vec2(0.0, 1.0)),
            ]
            .into_iter()
            .find(|(k, _)| i.consume_key(alt, *k))
            .map(|(_, d)| d)
        });
        let Some(to) = dir.and_then(|d| super::stage::neighbor(&self.key_rects, sel, d)) else {
            return;
        };
        let buttons = &mut g.cfg.page_mut().buttons;
        if to >= buttons.len() {
            return;
        }
        buttons.swap(sel, to);
        self.selected = to;
        self.focus_key = true;
        self.touch();
        let msg = tf("Tecla {} movida para a {}", &[&(sel + 1), &(to + 1)]);
        self.toasts.push(msg, Some("Desfazer"));
    }

    fn paste_key(&mut self, g: &mut runtime::Shared, sel: usize) {
        let Some(copied) = self.clipboard.clone() else {
            return;
        };
        let Some(b) = g.cfg.page_mut().buttons.get_mut(sel) else {
            return;
        };
        *b = copied;
        self.touch();
        let msg = tf("Colado na tecla {}", &[&(sel + 1)]);
        self.toasts.push(msg, Some("Desfazer"));
    }

    fn clear_key(&mut self, g: &mut runtime::Shared, sel: usize) {
        let Some(b) = g.cfg.page_mut().buttons.get_mut(sel) else {
            return;
        };
        *b = ButtonConfig::blank();
        self.touch();
        let msg = tf("Tecla {} limpa", &[&(sel + 1)]);
        self.toasts.push(msg, Some("Desfazer"));
    }

    /// Painel da tecla selecionada, numa coluna só: o nome, o que ela faz em cada gesto e a
    /// aparência.
    pub(crate) fn inspector(
        &mut self,
        root: &mut egui::Ui,
        g: &mut runtime::Shared,
        pal: &Palette,
        accent: Color32,
        width: f32,
    ) {
        let ctx = &root.ctx().clone();
        let frame = Frame::NONE
            .fill(pal.panel)
            .stroke(Stroke::new(1.0_f32, pal.line))
            .inner_margin(Margin::same(INSPECTOR_MARGIN as i8));
        let shown = egui::Panel::right("insp")
            .exact_size(width)
            .resizable(false)
            .frame(frame)
            .show(root, |ui| {
                let sel = self.selected.min(g.cfg.page().buttons.len() - 1);
                self.selected = sel;
                let targets = Targets::from(&g.cfg);
                let icon_px = g.icon_px;
                let profile = g.cfg.active_profile;
                self.picker.at = (profile, g.cfg.profiles[profile].active_page, sel);
                // Outra tecla volta ao toque: em "Segurar", ela pareceria não ter ação.
                let previous = self.inspected.replace(self.picker.at);
                if previous.is_some_and(|at| at != self.picker.at) {
                    self.gesture = Gesture::Tap;
                }
                let Some(b) = g.cfg.page().buttons.get(sel) else {
                    return;
                };
                let problem = checks::button_problem(b, &targets);
                let untestable = match b.action {
                    ButtonAction::None => Some(checks::NO_ACTION),
                    ButtonAction::Clock | ButtonAction::Monitor { .. } => Some(LIVE_UNTESTABLE),
                    _ => checks::action_problem(&b.action, &targets),
                };
                self.key_header(ui, g, sel, icon_px, untestable, (pal, accent));
                if let Some(problem) = problem {
                    let ink = theme::ensure_contrast(pal.bad, pal.panel, tokens::TEXT_MIN_CONTRAST);
                    let msg = RichText::new(format!("! {}", t(problem)))
                        .size(tokens::text::CAPTION)
                        .color(ink);
                    let shown = ui.label(msg);
                    widgets::live_region(ctx, shown.id);
                }
                ui.add_space(tokens::space::MD);
                let Some(b) = g.cfg.page_mut().buttons.get_mut(sel) else {
                    return;
                };
                gesture_bar(ui, b, &mut self.gesture, pal, accent);
                ui.add_space(tokens::space::SM);
                let cx = PaneCtx {
                    ctx,
                    pal,
                    accent,
                    targets: &targets,
                };
                // O que o painel mudou precisa voltar daqui: descartado, a edição não era gravada
                // nem entrava no desfazer.
                let changed = widgets::scroll_area(ui, cx.pal, |ui| {
                    let mut local_changed = gesture_pane(
                        ui,
                        &cx,
                        self.gesture,
                        b,
                        &mut self.recording,
                        &mut self.picker,
                        &mut self.open_page,
                    );
                    widgets::divider(ui, pal);
                    local_changed |= appearance_pane(ui, &cx, b, &mut self.recording);
                    local_changed
                });
                if changed {
                    self.touch();
                }
                if let Some(id) = self.open_page.take() {
                    self.go_to_page(g, id);
                }
            });
        widgets::landmark(
            ctx,
            shown.response.id,
            egui::accesskit::Role::Complementary,
            "Tecla selecionada",
        );
    }

    /// Miniatura, número, "Testar", menu e o nome, que se edita ali mesmo.
    fn key_header(
        &mut self,
        ui: &mut egui::Ui,
        g: &mut runtime::Shared,
        sel: usize,
        icon_px: u32,
        untestable: Option<&'static str>,
        (pal, accent): (&Palette, Color32),
    ) {
        let ctx = &ui.ctx().clone();
        ui.horizontal_top(|ui| {
            let (rect, _) = ui.allocate_exact_size(vec2(PREVIEW_KEY, PREVIEW_KEY), Sense::hover());
            if let Some(b) = g.cfg.page().buttons.get(sel) {
                let live = crate::obs::shown(b, &self.obs_live.state);
                let tex = self.key_tex.get(ctx, sel, &live, icon_px);
                let view = key_view(b, None, tex, false);
                widgets::paint_key(ui.painter(), rect, &view, false, false, pal, accent);
                // Tecla preta em painel preto: sem o filete, o ícone parecia solto.
                let rim = Stroke::new(1.0_f32, pal.control);
                let round = CornerRadius::from(tokens::radius::KEY);
                let inside = egui::StrokeKind::Inside;
                ui.painter().rect_stroke(rect, round, rim, inside);
            }
            ui.vertical(|ui| {
                self.quick_actions(ui, g, untestable, pal);
                let Some(b) = g.cfg.page_mut().buttons.get_mut(sel) else {
                    return;
                };
                // Sem nome, a dica é o que a tecla faz ("Vol +"), como no resto do editor.
                let hint = match key_title(b) {
                    Some(title) if b.appearance.text.trim().is_empty() => title,
                    _ => t("Nome da tecla").to_string(),
                };
                // Um campo por tecla: o desfazer do texto de uma não vaza para a outra.
                let name = ui
                    .push_id(("key-name", self.picker.at), |ui| {
                        widgets::text_area(ui, &mut b.appearance.text, &hint, pal, 1)
                    })
                    .inner;
                widgets::name(&name, "Nome da tecla");
                if name.on_hover_text(t("Enter quebra a linha")).changed() {
                    self.touch();
                }
            });
        });
    }
}
