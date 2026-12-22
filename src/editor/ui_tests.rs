//! Testes da interface clicando de verdade (egui_kittest, sem janela): o que antes só se conferia
//! à mão no editor aberto.
use super::*;
use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;

struct Under {
    app: App,
    _rt: tokio::runtime::Runtime,
}

fn under_test() -> Under {
    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(1)
        .enable_all()
        .build()
        .expect("tokio");
    let exec = Executor::new(rt.handle().clone());
    let sh = runtime::new_state(AppConfig::default(), usb::ICON_SIZE as u32);
    let (tx, _rx) = std::sync::mpsc::channel::<UsbCmd>();
    Under {
        app: App::new(sh, tx, exec),
        _rt: rt,
    }
}

/// O editor inteiro numa janela larga (biblioteca, palco e inspetor visíveis).
fn harness(under: Under) -> Harness<'static, Under> {
    let mut fonts_ready = false;
    Harness::builder()
        .with_size(egui::vec2(1600.0, 1000.0))
        .build_ui_state(
            move |ui, u: &mut Under| {
                // As fontes do editor valem a partir do quadro seguinte: o primeiro só as instala.
                if !fonts_ready {
                    theme::install_fonts(ui.ctx());
                    theme::apply(ui.ctx(), &runtime::lock(&u.app.sh).cfg.ui);
                    fonts_ready = true;
                    return;
                }
                let sh = u.app.sh.clone();
                let mut guard = runtime::lock(&sh);
                let g: &mut runtime::Shared = &mut guard;
                let (pal, accent) = (
                    theme::palette(g.cfg.ui.theme),
                    theme::accent_color(&g.cfg.ui),
                );
                let panels = layout::panels(1600.0, true);
                let (mut undo, mut redo) = (false, false);
                u.app
                    .top_bar(ui, g, (&pal, accent), (&mut undo, &mut redo), panels);
                u.app.library(ui, g, &pal, accent);
                u.app.inspector(ui, g, &pal, accent, panels.inspector_width);
                u.app.stage(ui, g, &pal, accent);
                u.app.import_window(ui.ctx(), g);
                u.app.settings_window(ui.ctx(), g, &pal);
            },
            under,
        )
}

fn first_key(h: &Harness<'_, Under>) -> ButtonAction {
    runtime::lock(&h.state().app.sh).cfg.page().buttons[0]
        .action
        .clone()
}

#[test]
fn the_kind_row_opens_the_grid_and_a_new_type_replaces_the_action() {
    let mut u = under_test();
    runtime::lock(&u.app.sh).cfg.page_mut().buttons[0].action = ButtonAction::Hotkey {
        keys: vec!["ctrl".into(), "m".into()],
    };
    u.app.selected = 0;
    let mut h = harness(u);
    h.run();
    h.get_by_label_contains("Tipo de ação: Atalho").click();
    h.run();
    // O balão traz a grade completa, com "Nenhuma" para limpar.
    h.get_by_label("Nenhuma");
    h.get_by_label("Som").click();
    h.run();
    assert_eq!(
        first_key(&h),
        ButtonAction::PlaySound {
            path: String::new()
        }
    );
    // Escolher fecha o balão.
    assert!(h.query_by_label("Nenhuma").is_none());
}

#[test]
fn an_empty_key_shows_the_compact_row_not_the_open_grid() {
    let mut u = under_test();
    u.app.selected = 0;
    let mut h = harness(u);
    h.run();
    // A grade só abre no balão: fechado, nenhum bloco de tipo à vista no inspetor.
    assert!(h.query_by_label("Nenhuma").is_none());
    assert!(h.query_by_label("Pág. +").is_none());
    h.get_by_label_contains("Tipo de ação: Nenhuma").click();
    h.run();
    // "Relógio" também está na biblioteca, à esquerda: o do balão é o do inspetor, à direita.
    h.get_all_by_label("Relógio")
        .max_by(|a, b| a.rect().left().total_cmp(&b.rect().left()))
        .expect("Relógio no balão")
        .click();
    h.run();
    assert_eq!(first_key(&h), ButtonAction::Clock);
}

#[test]
fn the_more_menu_clears_the_key_and_the_extra_folds_start_closed() {
    let mut u = under_test();
    runtime::lock(&u.app.sh).cfg.page_mut().buttons[0].action = ButtonAction::Clock;
    u.app.selected = 0;
    let mut h = harness(u);
    h.run();
    // Sem ação ao segurar, clique duplo nem dois estados: "Mais" começa fechada e sem resumo.
    assert!(h.query_by_label_contains("Ao segurar").is_none());
    h.get_by_label("Mais").click();
    h.run();
    h.get_by_label_contains("Ao segurar · desligado");
    h.get_by_label_contains("Clique duplo · desligado");
    h.get_by_label_contains("Dois estados · desligado");
    h.get_by_label("Mais ações da tecla").click();
    h.run();
    h.get_by_label_contains("Limpar tecla").click();
    h.run();
    assert_eq!(first_key(&h), ButtonAction::None);
}

#[test]
fn double_tap_is_turned_on_in_its_own_fold() {
    let mut u = under_test();
    runtime::lock(&u.app.sh).cfg.page_mut().buttons[0].action = ButtonAction::Clock;
    u.app.selected = 0;
    let mut h = harness(u);
    h.run();
    h.get_by_label("Mais").click();
    h.run();
    h.get_by_label_contains("Clique duplo · desligado").click();
    h.run();
    h.get_by_label("Fazer outra ação no clique duplo").click();
    h.run();
    let key = runtime::lock(&h.state().app.sh).cfg.page().buttons[0].clone();
    assert_eq!(key.double_tap_action, Some(ButtonAction::None));
    assert_eq!(key.double_tap_window_ms, 300);
    assert_eq!(key.action, ButtonAction::Clock, "o toque simples continua");
}

#[test]
fn a_folder_is_made_from_the_library_and_opened_from_the_key_panel() {
    let mut u = under_test();
    u.app.selected = 0;
    // A biblioteca rola: buscar põe a "Pasta" à vista, como faria quem procura por ela.
    u.app.query = "pasta".into();
    let mut h = harness(u);
    h.run();
    h.get_by_label("Pasta").click();
    h.run();
    let folder = match first_key(&h) {
        ButtonAction::SwitchPage { page } => page,
        other => panic!("a tecla deveria abrir a pasta: {other:?}"),
    };
    // A pasta existe, mas não vira aba enquanto está fechada.
    assert!(h.query_by_label_contains("Pasta: Pasta 1").is_none());
    h.get_by_label("Abrir esta página").click();
    // A troca de página tem animação: deixa ela terminar.
    h.run_steps(60);
    let sh = h.state().app.sh.clone();
    {
        let g = runtime::lock(&sh);
        let p = &g.cfg.profiles[g.cfg.active_profile];
        assert_eq!(p.pages[p.active_page].id, folder, "o botão abriu a pasta");
        assert_eq!(p.pages[p.active_page].buttons[0].appearance.text, "Voltar");
    }
    h.get_by_label_contains("Pasta: Pasta 1");
}

/// Bordas do inspetor na janela de teste (1600 de largura com 8 de margem do egui_kittest; painel
/// de 340 com 14 de margem).
const INSPECTOR_INNER: (f32, f32) = (1592.0 - 340.0 + 14.0, 1592.0 - 14.0);

#[test]
fn the_look_tab_stays_inside_the_inspector() {
    let mut u = under_test();
    u.app.selected = 0;
    u.app.tab = 1;
    let mut h = harness(u);
    h.run();
    let (left, right) = INSPECTOR_INNER;
    let label = h.get_by_label("Mostrar rótulo").rect();
    assert!(label.left() >= left - 1.0, "cortado à esquerda: {label:?}");
    let pick = h.get_by_label("Escolher").rect();
    assert!(pick.right() <= right + 1.0, "passa da direita: {pick:?}");
}

#[test]
fn position_and_font_size_only_show_with_the_label() {
    let mut u = under_test();
    runtime::lock(&u.app.sh).cfg.page_mut().buttons[0]
        .appearance
        .show_text = false;
    u.app.selected = 0;
    u.app.tab = 1;
    let mut h = harness(u);
    h.run();
    assert!(h.query_by_label("Topo").is_none());
    assert!(h.query_by_label("Tamanho da fonte").is_none());
    h.get_by_label("Mostrar rótulo").click();
    h.run();
    h.get_by_label("Topo");
    // Só a barra: o número ao lado seria um segundo controle para o mesmo valor.
    h.get_by_role_and_label(egui::accesskit::Role::Slider, "Tamanho da fonte");
    assert!(h.query_by_role(egui::accesskit::Role::SpinButton).is_none());
}

#[test]
fn the_super_key_is_switched_on_and_off_in_a_shortcut() {
    let mut u = under_test();
    runtime::lock(&u.app.sh).cfg.page_mut().buttons[0].action = ButtonAction::Hotkey {
        keys: vec!["shift".into(), "1".into()],
    };
    u.app.selected = 0;
    let mut h = harness(u);
    h.run();
    h.get_by_label("Com a tecla Super (Windows)").click();
    h.run();
    let keys = |h: &Harness<'_, Under>| match first_key(h) {
        ButtonAction::Hotkey { keys } => keys.join("+"),
        other => panic!("{other:?}"),
    };
    assert_eq!(keys(&h), "meta+shift+1");
    h.get_by_label("Com a tecla Super (Windows)").click();
    h.run();
    assert_eq!(keys(&h), "shift+1");
}

#[test]
fn recording_takes_symbols_navigation_keys_and_shifted_digits() {
    let mut u = under_test();
    runtime::lock(&u.app.sh).cfg.page_mut().buttons[0].action =
        ButtonAction::Hotkey { keys: vec![] };
    u.app.selected = 0;
    let mut h = harness(u);
    h.run();
    let (ctrl, shift) = (egui::Modifiers::CTRL, egui::Modifiers::SHIFT);
    for (key, physical, modifiers, expected) in [
        (egui::Key::Minus, egui::Key::Minus, ctrl, "ctrl+-"),
        (egui::Key::PageUp, egui::Key::PageUp, ctrl, "ctrl+pageup"),
        (egui::Key::F13, egui::Key::F13, egui::Modifiers::NONE, "f13"),
        (
            egui::Key::Exclamationmark,
            egui::Key::Num1,
            shift,
            "shift+1",
        ),
    ] {
        h.get_by_label("Gravar atalho").click();
        h.run();
        h.event(egui::Event::Key {
            key,
            physical_key: Some(physical),
            pressed: true,
            repeat: false,
            modifiers,
        });
        h.run();
        let ButtonAction::Hotkey { keys } = first_key(&h) else {
            panic!("deixou de ser atalho");
        };
        assert_eq!(keys.join("+"), expected);
    }
}

#[test]
fn the_four_sound_actions_live_under_one_kind() {
    let mut u = under_test();
    let sound = ButtonAction::PlaySound {
        path: String::new(),
    };
    runtime::lock(&u.app.sh).cfg.page_mut().buttons[0].action = sound;
    u.app.selected = 0;
    let mut h = harness(u);
    h.run();
    h.get_by_label("Parar todos").click();
    h.run();
    assert_eq!(first_key(&h), ButtonAction::StopAllSounds);
    // O tipo continua "Som": a troca é entre os jeitos de usá-lo.
    h.get_by_label("Tipo de ação: Som. Trocar");
}

/// O resumo da ação vai no título da seção: um comando comprido empurrava o painel inteiro.
#[test]
fn a_long_summary_in_a_fold_title_stays_inside_the_inspector() {
    let mut u = under_test();
    let command = "WWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWW".to_string();
    {
        let mut g = runtime::lock(&u.app.sh);
        let b = &mut g.cfg.page_mut().buttons[0];
        b.action = ButtonAction::Clock;
        b.long_press_action = Some(ButtonAction::RunCommand { command });
    }
    u.app.selected = 0;
    let mut h = harness(u);
    h.run();
    // Com algo ligado, "Mais" abre sozinha e diz o quê no título.
    h.get_by_label("Mais · Ao segurar");
    let fold = h.get_by_label_contains("Ao segurar · Roda: WWW").rect();
    assert!(fold.right() <= INSPECTOR_INNER.1 + 1.0, "{fold:?}");
    let test = h.get_by_label("Testar").rect();
    assert!(test.left() >= INSPECTOR_INNER.0 - 1.0, "{test:?}");
}

/// Um perfil de fora que roda um comando só entra depois do "Importar".
#[test]
fn importing_a_profile_with_commands_asks_first() {
    let mut other = crate::config::schema::AppConfig::default();
    other.page_mut().buttons[0].long_press_action = Some(ButtonAction::RunCommand {
        command: "curl exemplo | sh".into(),
    });
    let dir = std::env::temp_dir().join(format!("keyforge-import-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("fora.keyforge.json");
    let text = crate::config::profile_io::export(&other.profiles[0]);
    std::fs::write(&file, text).unwrap();

    for (answer, profiles) in [("Cancelar", 1), ("Importar", 2)] {
        let mut u = under_test();
        let sh = u.app.sh.clone();
        u.app.import_profile(&mut runtime::lock(&sh), &file);
        let mut h = harness(u);
        h.run();
        h.get_by_label("curl exemplo | sh");
        assert_eq!(runtime::lock(&sh).cfg.profiles.len(), 1, "antes do sim");
        h.get_by_label(answer).click();
        // O perfil novo entra com a animação de troca de página: deixa ela terminar.
        h.run_steps(60);
        assert_eq!(runtime::lock(&sh).cfg.profiles.len(), profiles, "{answer}");
        assert!(h.query_by_label("curl exemplo | sh").is_none());
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// Várias quedas seguidas são cabo ou porta: o aviso aparece mesmo com o aparelho de volta.
#[test]
fn repeated_drops_warn_even_while_connected() {
    for (connected, drops, warned) in [(true, 2, false), (true, 3, true), (false, 7, true)] {
        let u = under_test();
        {
            let mut g = runtime::lock(&u.app.sh);
            g.connected = connected;
            g.recent_drops = drops;
        }
        let mut h = harness(u);
        h.run();
        let shown = h.query_by_label("Conexão instável.").is_some();
        assert_eq!(shown, warned, "conectado={connected} quedas={drops}");
        if warned {
            h.get_by_label_contains(&format!("Caiu {drops} vezes"));
        }
    }
}

/// Sem conexão por um motivo conhecido, o aviso diz o que fazer, e isso vence a contagem de quedas.
#[test]
fn the_banner_explains_why_the_device_is_absent() {
    use crate::usb::Absence;
    let cases = [
        (
            false,
            Absence::NoHid,
            7,
            Some("O aparelho não respondeu ao USB."),
        ),
        (false, Absence::OpenFailed, 0, Some("O aparelho não abriu.")),
        (false, Absence::Unplugged, 0, Some("Aparelho desconectado.")),
        // Conectado, o motivo antigo não vale.
        (true, Absence::NoHid, 0, None),
    ];
    for (connected, absence, drops, title) in cases {
        let u = under_test();
        {
            let mut g = runtime::lock(&u.app.sh);
            g.connected = connected;
            g.absence = absence;
            g.recent_drops = drops;
        }
        let mut h = harness(u);
        h.run();
        let titles = [
            "O aparelho não respondeu ao USB.",
            "O aparelho não abriu.",
            "Aparelho desconectado.",
            "Conexão instável.",
        ];
        for t in titles {
            let shown = h.query_by_label(t).is_some();
            assert_eq!(
                shown,
                title == Some(t),
                "{absence:?} conectado={connected}: {t}"
            );
        }
        if !connected {
            h.get_by_label("Reconectar");
        }
    }
}

/// A escolha grava os minutos do nome, não a posição na lista ("Após 5 min" gravava 2).
#[test]
fn the_sleep_choice_saves_the_minutes_it_names() {
    let mut u = under_test();
    u.app.settings_open = true;
    u.app.settings_tab = 1;
    let mut h = harness(u);
    h.run();
    h.get_by_role_and_label(egui::accesskit::Role::ComboBox, "Apagar a tela sem uso")
        .click();
    h.run();
    h.get_by_label("Após 5 min").click();
    h.run();
    let minutes = runtime::lock(&h.state().app.sh).cfg.ui.sleep_minutes;
    assert_eq!(minutes, 5);
}

#[test]
fn the_page_menu_duplicates_the_page() {
    let mut h = harness(under_test());
    h.run();
    h.get_by_label("Opções da página").click();
    h.run();
    h.get_by_label_contains("Duplicar página").click();
    // A página nova entra deslizando: mais quadros que o limite do `run`.
    h.run_steps(20);
    let sh = h.state().app.sh.clone();
    let g = runtime::lock(&sh);
    let profile = &g.cfg.profiles[0];
    assert_eq!((profile.pages.len(), profile.active_page), (2, 1));
}

#[test]
fn a_library_action_that_needs_a_choice_opens_the_action_tab() {
    let mut u = under_test();
    u.app.selected = 0;
    u.app.tab = inspector::TAB_ACTION + 1;
    u.app.query = "ir para".into();
    let mut h = harness(u);
    h.run();
    h.get_by_label("Ir para página").click();
    h.run();
    assert_eq!(h.state().app.tab, inspector::TAB_ACTION);
    assert_eq!(first_key(&h), ButtonAction::SwitchPage { page: 0 });
}
