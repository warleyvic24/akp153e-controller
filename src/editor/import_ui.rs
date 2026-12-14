//! Importar um perfil. Um arquivo de fora pode trazer comandos e webhooks, que rodam ao apertar a
//! tecla: se ele traz algo assim, a janela mostra tudo e só importa depois do "sim".
use super::{theme, tokens, widgets, App};
use crate::config::profile_io::{self, Incoming};
use crate::config::profile_review::{outside_actions, OutsideAction, OutsideKind};
use crate::config::schema::AppConfig;
use crate::service::runtime;
use crate::strings::{t, tf};
use eframe::egui::{self, RichText};

const MODAL_ID: &str = "import-review";
const MODAL_WIDTH: f32 = 560.0;
const LIST_HEIGHT: f32 = 320.0;
/// O nome vem do arquivo: cortado, para caber no título.
const NAME_CHARS: usize = 40;

/// Arquivo lido, à espera da resposta.
pub(crate) struct Review {
    incoming: Incoming,
    actions: Vec<OutsideAction>,
}

fn kind_label(kind: OutsideKind) -> &'static str {
    match kind {
        OutsideKind::Command => "Roda um comando",
        OutsideKind::Program => "Abre um programa",
        OutsideKind::Webhook => "Chama um webhook",
        OutsideKind::Site => "Abre um site",
        OutsideKind::Typing => "Digita um texto",
    }
}

fn read(path: &std::path::Path) -> Result<Incoming, String> {
    if std::fs::metadata(path).is_ok_and(|m| m.len() > profile_io::MAX_FILE_BYTES) {
        return Err(t("arquivo grande demais").to_string());
    }
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    profile_io::parse(&text).map_err(|e| e.to_string())
}

impl App {
    /// Lê o arquivo; sem nada que aja fora do Keyforge importa direto, senão abre a revisão.
    pub(crate) fn import_profile(&mut self, g: &mut runtime::Shared, path: &std::path::Path) {
        match read(path) {
            Ok(incoming) => {
                let actions = outside_actions(incoming.profile());
                if actions.is_empty() {
                    self.finish_import(g, incoming);
                } else {
                    self.import_review = Some(Review { incoming, actions });
                }
            }
            Err(e) => self.import_failed(&e),
        }
    }

    fn import_failed(&mut self, why: &str) {
        self.toasts
            .push(tf("Não foi possível importar: {}", &[&why]), None);
    }

    fn finish_import(&mut self, g: &mut runtime::Shared, incoming: Incoming) {
        let Some(icons) = crate::platform::icon_dir() else {
            self.import_failed(t("sem pasta de configuração"));
            return;
        };
        let mut cfg: AppConfig = g.cfg.clone();
        let index = profile_io::add(&mut cfg, incoming, &icons);
        g.cfg = cfg;
        g.cfg.active_profile = index;
        self.selected = 0;
        self.touch_nav();
        let name = g.cfg.profiles[index].name.clone();
        self.toasts
            .push(tf("Perfil “{}” importado", &[&name]), Some("Desfazer"));
    }

    /// A revisão do arquivo, enquanto houver uma pendente.
    pub(crate) fn import_window(&mut self, ctx: &egui::Context, g: &mut runtime::Shared) {
        let Some(review) = &self.import_review else {
            return;
        };
        let pal = theme::palette(g.cfg.ui.theme);
        let name: String = review
            .incoming
            .profile()
            .name
            .chars()
            .take(NAME_CHARS)
            .collect();
        let title = tf("Importar “{}”?", &[&name]);
        let (answer, close) = widgets::modal(ctx, MODAL_ID, &title, MODAL_WIDTH, &pal, |ui| {
            ui.label(t("As teclas deste perfil fazem isto no seu PC quando apertadas. Importe só se reconhecer tudo."));
            ui.add_space(tokens::space::MD);
            widgets::scroll_list(ui, LIST_HEIGHT, |ui| {
                for a in &review.actions {
                    let mut head = t(kind_label(a.kind)).to_string();
                    if a.count > 1 {
                        head = format!("{head} ({}x)", a.count);
                    }
                    let size = tokens::text::CAPTION;
                    ui.label(RichText::new(head).size(size).color(pal.muted));
                    // Inteiro, quebrando em qualquer ponto: nada fica fora da vista.
                    let text = RichText::new(&a.detail).monospace().color(pal.fg);
                    ui.add(egui::Label::new(text).wrap());
                    ui.add_space(tokens::space::SM);
                }
            });
            ui.add_space(tokens::space::MD);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let (yes, no) = (widgets::ButtonKind::Primary, widgets::ButtonKind::Secondary);
                let import = widgets::button(ui, None, "Importar", yes, true, 0.0, &pal).clicked();
                let cancel = widgets::button(ui, None, "Cancelar", no, true, 0.0, &pal).clicked();
                import.then_some(true).or(cancel.then_some(false))
            })
            .inner
        });
        if answer.is_none() && !close {
            return;
        }
        let review = self.import_review.take();
        if !close {
            widgets::modal_closed(ctx, MODAL_ID);
        }
        if let (Some(true), Some(review)) = (answer, review) {
            self.finish_import(g, review.incoming);
        }
    }
}
