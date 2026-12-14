//! Janela modal do editor.
use super::*;

/// Quadros, desde a abertura de um modal, em que o foco ainda é trazido para dentro dele.
const MODAL_FOCUS_FRAMES: u64 = 3;
/// Respiro interno das janelas modais.
const MODAL_PADDING: i8 = 20;

/// Janela modal do editor: no centro, com o fundo escurecido, título e X. Esc, o X ou um clique
/// fora pedem para fechar (o segundo valor). `title` já vem traduzido.
pub fn modal<R>(
    ctx: &egui::Context,
    id: &str,
    title: &str,
    width: f32,
    pal: &Palette,
    body: impl FnOnce(&mut Ui) -> R,
) -> (R, bool) {
    let frame = egui::Frame::NONE
        .fill(pal.panel)
        .stroke(Stroke::new(1.0_f32, pal.line))
        .corner_radius(CornerRadius::from(radius::CARD + 4.0))
        .inner_margin(egui::Margin::same(MODAL_PADDING))
        .shadow(crate::editor::theme::shadow(
            elevation::MODAL,
            ctx.global_style().visuals.dark_mode,
        ));
    let mut close = false;
    let modal_id = egui::Id::unique(id);
    // Foco do teclado ao abrir: entra no modal (no X, se o corpo não pedir outro) e, ao fechar,
    // volta ao controle que o abriu (WCAG 2.4.3).
    let opener_key = modal_id.with("opener");
    let first_frame = ctx
        .data(|d| d.get_temp::<Option<egui::Id>>(opener_key))
        .is_none();
    let opened_key = modal_id.with("opened-frame");
    if first_frame {
        let opener = ctx.memory(egui::Memory::focused);
        let now = ctx.cumulative_frame_nr();
        ctx.data_mut(|d| {
            d.insert_temp(opener_key, opener);
            d.insert_temp(opened_key, now);
        });
    }
    // Os primeiros quadros do modal: o egui primeiro mede a janela (invisível) e um pedido de foco
    // nesse quadro pode se perder.
    let just_opened = ctx.cumulative_frame_nr()
        < ctx.data(|d| d.get_temp::<u64>(opened_key)).unwrap_or(0) + MODAL_FOCUS_FRAMES;
    let shown = egui::Modal::new(modal_id).frame(frame).show(ctx, |ui| {
        ui.set_width(width);
        ui.horizontal(|ui| {
            let title = ui.label(
                RichText::new(title)
                    .font(crate::editor::theme::display_font(text::TITLE_LG))
                    .color(pal.fg),
            );
            heading(ui.ctx(), title.id);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let x = icon_button(ui, "close", "Fechar", true, pal);
                // Foco ainda fora (no botão que abriu, atrás do fundo escuro) ou em lugar nenhum:
                // traz para o X. Se o corpo pedir foco (a busca), o pedido dele vence.
                let focused = ui.ctx().memory(egui::Memory::focused);
                let opener = ui
                    .ctx()
                    .data(|d| d.get_temp::<Option<egui::Id>>(opener_key))
                    .flatten();
                if just_opened && (focused.is_none() || focused == opener) {
                    x.request_focus();
                }
                close = x.clicked();
            });
        });
        ui.add_space(space::SM);
        ui.painter().hline(
            ui.min_rect().x_range(),
            ui.cursor().top(),
            Stroke::new(1.0_f32, pal.line),
        );
        ui.add_space(space::LG);
        body(ui)
    });
    let close = close || shown.should_close();
    // Diálogo modal com o título como nome: o leitor de tela anuncia "Preferências, diálogo".
    ctx.accesskit_node_builder(shown.response.id, |node| {
        node.set_role(egui::accesskit::Role::Dialog);
        node.set_modal();
        node.set_label(title.to_string());
    });
    if close {
        let opener = ctx.data_mut(|d| d.remove_temp::<Option<egui::Id>>(opener_key));
        if let Some(Some(opener)) = opener {
            ctx.memory_mut(|m| m.request_focus(opener));
        }
    }
    (shown.inner, close)
}

/// Esquece o foco guardado por `modal` quando ele fecha por outro caminho (escolher um app
/// fecha a lista sem passar pelo X): na próxima abertura o foco entra de novo no modal.
pub fn modal_closed(ctx: &egui::Context, id: &str) {
    let opener_key = egui::Id::unique(id).with("opener");
    let opener = ctx.data_mut(|d| d.remove_temp::<Option<egui::Id>>(opener_key));
    if let Some(Some(opener)) = opener {
        ctx.memory_mut(|m| m.request_focus(opener));
    }
}
