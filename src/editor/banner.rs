//! Aviso acima do aparelho quando a ligação com ele não vai bem: serviço parado, desconectado ou
//! caindo toda hora.
use super::theme::{self, Palette};
use super::{tokens, widgets};
use crate::platform::shell;
use crate::service::runtime;
use crate::strings::{t, tf};
use crate::usb::Absence;
use eframe::egui::{self, CornerRadius, Frame, Margin, RichText, Stroke};

const BANNER_TINT: f32 = 0.10;
const BANNER_STROKE_TINT: f32 = 0.45;
const BANNER_ICON: f32 = 18.0;

pub(super) struct Warning {
    icon: &'static str,
    title: &'static str,
    body: String,
    /// Ícone, nome e efeito do botão; sem ele não há o que clicar (é o cabo).
    button: Option<(&'static str, &'static str, fn())>,
}

fn reconnect() {
    let _ = shell::send("reconnect");
}

/// O que dizer agora, se algo precisa ser dito.
pub(super) fn warning(g: &runtime::Shared) -> Option<Warning> {
    if !g.service_running {
        // Sem serviço, nada chega ao aparelho: o botão o inicia em vez de pedir uma reconexão que
        // ninguém atenderia.
        return Some(Warning {
            icon: "power",
            title: "Serviço parado.",
            body: t("Ele é quem fala com o aparelho; sem ele as teclas não respondem.").into(),
            button: Some(("play", "Iniciar serviço", shell::start_service)),
        });
    }
    let button = (!g.connected).then_some(("refresh-cw", "Reconectar", reconnect as fn()));
    // Sem conexão por um motivo conhecido: dizer o que fazer vale mais que a contagem de quedas.
    if !g.connected {
        if let Some((title, body)) = absence_text(g.absence) {
            return Some(Warning {
                icon: "unplug",
                title,
                body: t(body).into(),
                button,
            });
        }
    }
    if g.unstable() {
        return Some(Warning {
            icon: "unplug",
            title: "Conexão instável.",
            body: tf(
                "Caiu {} vezes em 5 min. Troque o cabo ou a porta USB (sem hub).",
                &[&g.recent_drops],
            ),
            button,
        });
    }
    (!g.connected).then(|| Warning {
        icon: "unplug",
        title: "Aparelho desconectado.",
        body: t("Suas alterações ficam salvas e vão ao aparelho ao reconectar.").into(),
        button,
    })
}

/// Título e texto para um motivo de ausência que pede ação; `None` se for só o cabo fora.
fn absence_text(absence: Absence) -> Option<(&'static str, &'static str)> {
    match absence {
        Absence::Unplugged => None,
        Absence::NoHid => Some((
            "O aparelho não respondeu ao USB.",
            "O sistema o vê, mas não conseguiu ativá-lo. Tire e ponha o cabo; se voltar a \
             acontecer, ligue direto no computador, em outra porta e com outro cabo.",
        )),
        Absence::OpenFailed => Some((
            "O aparelho não abriu.",
            "Ele foi encontrado, mas sem acesso: falta permissão (no Linux, a regra udev do \
             docs/LINUX.md) ou outro programa o está usando, como o app do fabricante.",
        )),
    }
}

/// Desenha o aviso com a largura do aparelho.
pub(super) fn show(ui: &mut egui::Ui, pal: &Palette, warning: &Warning, width: f32) {
    let fill = theme::mix(pal.panel, pal.bad, BANNER_TINT);
    let line = theme::mix(pal.line, pal.bad, BANNER_STROKE_TINT);
    ui.allocate_ui(egui::vec2(width, 0.0), |ui| {
        Frame::NONE
            .fill(fill)
            .stroke(Stroke::new(1.0_f32, line))
            .corner_radius(CornerRadius::from(tokens::radius::CARD))
            .inner_margin(Margin::symmetric(14, 10))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if let Some((icon, name, act)) = warning.button {
                            let kind = widgets::ButtonKind::Secondary;
                            if widgets::button(ui, Some(icon), name, kind, true, 0.0, pal).clicked()
                            {
                                act();
                            }
                        }
                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            let min = tokens::COMPONENT_MIN_CONTRAST;
                            let ink = theme::ensure_contrast(pal.bad, fill, min);
                            widgets::icon(ui, warning.icon, BANNER_ICON, ink);
                            ui.horizontal_wrapped(|ui| {
                                ui.label(RichText::new(t(warning.title)).strong());
                                ui.label(&warning.body);
                            });
                        });
                    });
                });
            });
    });
    ui.add_space(tokens::space::SM + 2.0);
}
