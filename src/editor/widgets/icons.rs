//! Ícones da interface (Lucide), desenhados como textura branca e tingidos na hora.
use super::*;

/// Nome Lucide de cada ícone de interface que o editor pede pelo nome curto antigo.
pub const UI_ICONS: [(&str, &str); 32] = [
    ("play", "play"),
    ("next", "skip-forward"),
    ("prev", "skip-back"),
    ("volup", "volume-2"),
    ("voldown", "volume-1"),
    ("mute", "volume-x"),
    ("copy", "copy"),
    ("paste", "clipboard-paste"),
    ("calc", "calculator"),
    ("page", "file-text"),
    ("globe", "globe"),
    ("bolt", "zap"),
    ("lock", "lock"),
    ("folder", "folder"),
    ("app", "app-window"),
    ("user", "user"),
    ("undo", "undo-2"),
    ("redo", "redo-2"),
    ("settings", "settings"),
    ("trash", "trash"),
    ("search", "search"),
    ("grip", "grip-vertical"),
    ("more", "ellipsis"),
    ("close", "x"),
    ("plus", "plus"),
    ("keyboard", "keyboard"),
    ("ban", "ban"),
    ("music", "disc-3"),
    ("mixer", "sliders-horizontal"),
    ("chevron", "chevron-down"),
    ("image", "image"),
    ("keyforge", "keyforge"),
];
/// Maior textura de ícone de interface (px físicos); acima disso o ícone é decoração de palco.
const UI_ICON_MAX_PX: f32 = 128.0;

/// Id Lucide (`lucide:nome`) de um ícone de interface: o nome curto antigo, um id já completo
/// ou um nome Lucide solto.
pub(crate) fn lucide_id(name: &str) -> String {
    use crate::graphics::icon_library::PREFIX;
    if name.starts_with(PREFIX) {
        return name.to_string();
    }
    let lucide = UI_ICONS
        .iter()
        .find(|(short, _)| *short == name)
        .map_or(name, |(_, l)| *l);
    format!("{PREFIX}{lucide}")
}

/// Texturas brancas dos ícones de interface, por id e tamanho em pixels físicos. A cor vem do
/// tingimento na hora de desenhar, então trocar tema ou destaque não cria texturas novas.
type UiIconCache =
    std::sync::Arc<std::sync::Mutex<std::collections::HashMap<(String, u32), egui::TextureHandle>>>;

fn ui_icon_texture(ctx: &egui::Context, id: &str, px: u32) -> Option<egui::TextureId> {
    let cache: UiIconCache = ctx.data_mut(|d| {
        d.get_temp_mut_or_default::<UiIconCache>(egui::Id::unique("ui-icon-textures"))
            .clone()
    });
    let mut cache = crate::sync::lock(&cache);
    if let Some(tex) = cache.get(&(id.to_string(), px)) {
        return Some(tex.id());
    }
    let white = crate::config::schema::RGBAColor {
        r: 255,
        g: 255,
        b: 255,
        a: 255,
    };
    let img = crate::graphics::icon_library::render(id, px, white)?;
    let image = egui::ColorImage::from_rgba_unmultiplied([px as usize; 2], img.as_raw());
    let handle = ctx.load_texture(
        format!("ui-icon:{id}:{px}"),
        image,
        egui::TextureOptions::LINEAR,
    );
    let tex = handle.id();
    cache.insert((id.to_string(), px), handle);
    Some(tex)
}

/// Ícone de interface (barra, botões, menus): o Lucide de verdade, renderizado pelo `resvg` no
/// tamanho exato da tela (nítido em qualquer escala) e tingido com `color`. Se o nome não existir
/// na biblioteca, cai no desenho a traço embutido.
pub fn ui_icon(p: &Painter, center: Pos2, size: f32, name: &str, color: Color32) {
    let ppp = p.pixels_per_point();
    let px = (size * ppp).round().clamp(8.0, UI_ICON_MAX_PX);
    match ui_icon_texture(p.ctx(), &lucide_id(name), px as u32) {
        Some(tex) => {
            // Alinha à grade de pixels físicos: sem isso o traço de 2 px borra em meio pixel.
            let side = px / ppp;
            let min = center - vec2(side, side) / 2.0;
            let min = pos2((min.x * ppp).round() / ppp, (min.y * ppp).round() / ppp);
            let rect = Rect::from_min_size(min, vec2(side, side));
            let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
            p.image(tex, rect, uv, color);
        }
        None => paint_icon(p, center, size, name, color),
    }
}

/// Ícone de interface como elemento do layout (ao lado de um texto, num título).
pub fn icon(ui: &mut Ui, name: &str, size: f32, color: Color32) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
    ui_icon(ui.painter(), rect.center(), size, name, color);
    resp
}

pub fn paint_icon(p: &Painter, center: Pos2, size: f32, name: &str, color: Color32) {
    let scale = size / 24.0;
    let origin = center - vec2(size / 2.0, size / 2.0);
    let stroke = Stroke::new((scale * 1.9).max(1.2), color);
    for line in crate::graphics::icons::strokes(name) {
        let points: Vec<Pos2> = line
            .iter()
            .map(|(x, y)| origin + vec2(x * scale, y * scale))
            .collect();
        p.add(egui::Shape::line(points, stroke));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_ui_icon_maps_to_a_real_lucide_icon() {
        for (short, _) in UI_ICONS {
            let id = lucide_id(short);
            // Ou é um ícone Lucide real, ou um ícone built-in (como "keyforge") que mapeia para si mesmo
            assert!(
                crate::graphics::icon_library::find(&id).is_some() || short == "keyforge",
                "{short} -> {id}"
            );
        }
        assert_eq!(lucide_id("lucide:mic"), "lucide:mic");
        assert_eq!(lucide_id("close"), "lucide:x");
    }

    #[test]
    fn ui_icons_render_as_white_textures_once_per_size() {
        let ctx = egui::Context::default();
        let a = ui_icon_texture(&ctx, "lucide:x", 18).expect("x");
        let b = ui_icon_texture(&ctx, "lucide:x", 18).expect("x");
        assert_eq!(a, b);
        assert!(ui_icon_texture(&ctx, "lucide:nao-existe", 18).is_none());
    }
}
