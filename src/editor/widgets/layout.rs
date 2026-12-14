//! Títulos, seções, etiquetas, cartões e área de rolagem.
use super::*;

const CHIP_DOT: f32 = 3.0;
const FOLD_CHEVRON: f32 = 15.0;
const KBD_RADIUS: f32 = 5.0;
const CHIP_FILL: f32 = 0.14;
const CHIP_STROKE: f32 = 0.45;

/// Quanto o título de seção puxa da cor do texto (0 = apagado, 1 = texto).
const SECTION_INK: f32 = 0.45;

/// Rótulo de seção em caixa alta. Sem espaçamento artificial entre letras: o espaço fino que
/// simulava isso era lido letra por letra por leitores de tela e quebrava busca e cópia.
/// Devolve o id do rótulo, para o campo que ele nomeia usar `labelled_by` (leitores de tela).
pub fn section(ui: &mut Ui, text: &str, pal: &Palette) -> egui::Id {
    let text = crate::strings::t(text);
    // Respiro maior acima do que abaixo: o título cola no que nomeia e se separa do grupo anterior.
    ui.add_space(space::MD);
    // Caixa normal e um tom acima do texto apagado: título de seção se lê, não se decifra.
    let id = ui
        .label(
            RichText::new(text)
                .size(text::BODY - 1.0)
                .strong()
                .color(crate::editor::theme::mix(pal.muted, pal.fg, SECTION_INK)),
        )
        .id;
    heading(ui.ctx(), id);
    id
}

/// Etiqueta de estado com ponto e fundo na própria cor (conectado, salvo...). O texto nunca fica
/// abaixo de 4,5:1 sobre o fundo tingido; o estado vai por escrito, não só pela cor.
pub fn status_chip(ui: &mut Ui, label: &str, color: Color32) -> Response {
    let label = crate::strings::t(label);
    let fill = crate::editor::theme::mix(ui.visuals().panel_fill, color, CHIP_FILL);
    let ink = crate::editor::theme::ensure_contrast(color, fill, TEXT_MIN_CONTRAST);
    egui::Frame::NONE
        .fill(fill)
        .stroke(Stroke::new(1.0_f32, color.gamma_multiply(CHIP_STROKE)))
        .corner_radius(CornerRadius::from(radius::PILL))
        .inner_margin(egui::Margin::symmetric(space::MD as i8, 4))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.x = space::SM;
            ui.horizontal(|ui| {
                let (dot, _) =
                    ui.allocate_exact_size(vec2(CHIP_DOT * 2.0, CHIP_DOT * 2.0), Sense::hover());
                let p = ui.painter();
                p.circle_filled(dot.center(), CHIP_DOT + 2.5, ink.gamma_multiply(0.18));
                p.circle_filled(dot.center(), CHIP_DOT, ink);
                let text = ui.label(
                    RichText::new(label)
                        .size(text::CAPTION + 0.5)
                        .strong()
                        .color(ink),
                );
                // Mudou de "No aparelho" para "Desconectado": quem não vê a tela também fica sabendo.
                live_region(ui.ctx(), text.id);
                text
            })
            .inner
        })
        .response
}

/// Seção recolhível do inspetor: título, e quando fechada um resumo do que tem dentro (para não
/// esconder o que a tecla faz). `on` diz se a seção está em uso: só então começa aberta.
pub fn fold(
    ui: &mut Ui,
    id: &str,
    title: &str,
    summary: Option<String>,
    on: bool,
    pal: &Palette,
    body: impl FnOnce(&mut Ui),
) {
    let title = crate::strings::t(title);
    let header = match summary {
        Some(s) => format!("{title} · {s}"),
        None => title.to_string(),
    };
    // O título não quebra nem encolhe sozinho: um resumo longo alargava o painel inteiro.
    let spacing = ui.spacing();
    let width = ui.available_width() - spacing.indent - 2.0 * spacing.button_padding.x;
    let font = egui::TextStyle::Button.resolve(ui.style());
    let mut job = egui::text::LayoutJob::simple_singleline(header, font, pal.fg);
    job.wrap = egui::text::TextWrapping::truncate_at_width(width);
    let header = ui.painter().layout_job(job);
    ui.add_space(space::XS);
    let chevron = pal.muted;
    egui::CollapsingHeader::new(header)
        .id_salt(id)
        .default_open(on)
        .icon(move |ui, openness, resp| {
            // Durante a abertura as duas setas se fundem: a seta parece girar em vez de pular.
            for (name, alpha) in [
                ("chevron-right", 1.0 - openness),
                ("chevron-down", openness),
            ] {
                if alpha > 0.0 {
                    ui_icon(
                        ui.painter(),
                        resp.rect.center(),
                        FOLD_CHEVRON,
                        name,
                        chevron.gamma_multiply(alpha),
                    );
                }
            }
        })
        .show(ui, body);
}

/// Placeholder de campo. O tema força a cor do texto (`override_text_color`), o que deixava a dica
/// idêntica a um valor digitado; com cor própria (`muted`, 4,5:1) ela se distingue sem sumir.
pub fn hint(text: &str, pal: &Palette) -> RichText {
    RichText::new(crate::strings::t(text)).color(pal.muted)
}

/// Texto de tecla ao estilo "kbd".
pub fn kbd(ui: &mut Ui, label: &str, pal: &Palette) {
    egui::Frame::NONE
        .fill(pal.raise)
        .stroke(Stroke::new(1.0_f32, pal.line))
        .corner_radius(CornerRadius::from(KBD_RADIUS))
        .inner_margin(egui::Margin::symmetric(8, 2))
        .show(ui, |ui| {
            ui.label(
                RichText::new(label.to_uppercase())
                    .monospace()
                    .size(text::CAPTION),
            )
        });
}

/// Área de rolagem padrão: barra fina, sem excesso de preenchimento.
pub fn scroll_area<R>(_ui: &mut Ui, _pal: &Palette, add: impl FnOnce(&mut Ui) -> R) -> R {
    egui::ScrollArea::vertical()
        .auto_shrink([false; 2])
        .show(_ui, add)
        .inner
}

/// Lista que cresce com o conteúdo até `max_height` e daí em diante rola (para janelas modais).
pub fn scroll_list<R>(ui: &mut Ui, max_height: f32, add: impl FnOnce(&mut Ui) -> R) -> R {
    egui::ScrollArea::vertical()
        .max_height(max_height)
        .auto_shrink([false, true])
        .show(ui, add)
        .inner
}

/// Filete entre grupos de um painel (conteúdo / cor / ícone...): separa blocos sem caixas
/// aninhadas, que no preto puro pesam mais do que organizam.
pub fn divider(ui: &mut Ui, pal: &Palette) {
    ui.add_space(space::SM);
    let y = ui.cursor().top();
    ui.painter()
        .hline(ui.max_rect().x_range(), y, Stroke::new(1.0_f32, pal.line));
    ui.add_space(space::XS);
}

/// Cartão com sombra suave para agrupamento visual de conteúdo relacionado.
pub fn card<R>(ui: &mut Ui, pal: &Palette, add: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::NONE
        .fill(pal.raise)
        .stroke(Stroke::new(1.0_f32, pal.line))
        .corner_radius(CornerRadius::from(radius::CARD))
        .inner_margin(egui::Margin::same(space::LG as i8 - 2))
        .shadow(crate::editor::theme::shadow(
            elevation::CARD,
            ui.visuals().dark_mode,
        ))
        .show(ui, add)
        .inner
}
