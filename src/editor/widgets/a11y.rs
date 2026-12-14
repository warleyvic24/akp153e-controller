//! Papéis e nomes para leitores de tela.
use super::*;

/// Marca um rótulo como título (WCAG 1.3.1): o leitor de tela pula de seção em seção com `H`.
pub fn heading(ctx: &egui::Context, id: egui::Id) {
    ctx.accesskit_node_builder(id, |node| {
        node.set_role(egui::accesskit::Role::Heading);
        // O egui guarda o texto de um rótulo em `value`; um título se nomeia por `label`, e é
        // por ele que os campos ligados com `labelled_by` recebem o nome.
        if let Some(text) = node.value().map(str::to_string) {
            node.set_label(text);
            node.clear_value();
        }
    });
}

/// Dá papel e nome a uma região da janela (barra, biblioteca, inspetor, palco): o leitor de tela
/// lista essas regiões e pula direto para elas (WCAG 1.3.1 e 2.4.1).
pub fn landmark(ctx: &egui::Context, id: egui::Id, role: egui::accesskit::Role, name: &str) {
    let name = crate::strings::t(name).to_string();
    ctx.accesskit_node_builder(id, |node| {
        node.set_role(role);
        node.set_label(name);
    });
}

/// Região viva: o leitor de tela lê o texto dela quando muda, sem tirar o foco de onde está
/// (avisos, gravação de atalho, erros). WCAG 4.1.3.
pub fn live_region(ctx: &egui::Context, id: egui::Id) {
    ctx.accesskit_node_builder(id, |node| {
        node.set_live(egui::accesskit::Live::Polite);
    });
}

/// Nome falado de um controle que não tem rótulo visível ao lado (campo de busca, seletor).
pub fn name(resp: &Response, label: &str) {
    resp.ctx
        .accesskit_node_builder(resp.id, |node| node.set_label(crate::strings::t(label)));
}
