use super::*;

#[test]
fn roundtrips_default_config() {
    let c = AppConfig::default();
    let back: AppConfig = serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
    assert_eq!(back.page().buttons.len(), 15);
}

#[test]
fn sanitize_repairs_broken_config() {
    let broken = AppConfig {
        schema_version: SCHEMA_VERSION,
        profiles: vec![Profile {
            id: 0,
            name: "x".into(),
            pages: vec![],
            active_page: 9,
            auto_app: None,
        }],
        active_profile: 7,
        ui: UiSettings::default(),
        obs: ObsSettings::default(),
    };
    assert_eq!(broken.sanitized().page().buttons.len(), 15);
    assert_eq!(
        AppConfig {
            schema_version: SCHEMA_VERSION,
            profiles: vec![],
            active_profile: 0,
            ui: UiSettings::default(),
            obs: ObsSettings::default(),
        }
        .sanitized()
        .page()
        .rows,
        3
    );
}

#[test]
fn migrates_legacy_index_targets_to_ids() {
    let mut cfg = AppConfig {
        schema_version: 1,
        ..Default::default()
    };
    cfg.profiles[0].pages[0].id = 0;
    cfg.profiles[0].id = 0;
    cfg.profiles[0].pages.push(Page::new("Page 2", 3, 5));
    cfg.profiles[0].pages[0].buttons[0].action = ButtonAction::SwitchPage { page: 1 };
    let cfg = cfg.sanitized();
    let p = &cfg.profiles[0];
    assert_eq!(cfg.schema_version, SCHEMA_VERSION);
    assert_eq!((p.pages[0].id, p.pages[1].id), (1, 2));
    assert_eq!(
        p.pages[0].buttons[0].action,
        ButtonAction::SwitchPage { page: 2 }
    );
}

#[test]
fn migration_also_covers_toggled_actions_and_multi_action_steps() {
    let mut cfg = AppConfig {
        schema_version: 1,
        ..Default::default()
    };
    cfg.profiles[0].pages[0].id = 0;
    cfg.profiles[0].id = 0;
    cfg.profiles[0].pages.push(Page::new("Page 2", 3, 5));
    let b = &mut cfg.profiles[0].pages[0].buttons[0];
    b.toggled_action = Some(ButtonAction::SwitchPage { page: 1 });
    b.action = ButtonAction::MultiAction {
        steps: vec![
            ButtonAction::Delay { ms: 10 },
            ButtonAction::SwitchProfile { profile: 0 },
        ],
    };
    let cfg = cfg.sanitized();
    let b = &cfg.profiles[0].pages[0].buttons[0];
    assert_eq!(b.toggled_action, Some(ButtonAction::SwitchPage { page: 2 }));
    assert_eq!(
        b.action,
        ButtonAction::MultiAction {
            steps: vec![
                ButtonAction::Delay { ms: 10 },
                ButtonAction::SwitchProfile { profile: 1 },
            ],
        }
    );
}

#[cfg(unix)]
#[test]
fn saved_config_is_readable_only_by_its_owner() {
    use std::os::unix::fs::PermissionsExt;
    let dir = std::env::temp_dir().join(format!("akp_cfg_mode_{}", std::process::id()));
    let path = dir.join("config.json");
    // Um arquivo antigo, legível por todos, fica restrito na próxima gravação.
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(&path, "{}").unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
    AppConfig::default().save_to(&path).unwrap();
    let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode, 0o600);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn locked_jobs_never_overlap() {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;
    let busy = Arc::new(AtomicBool::new(false));
    let workers: Vec<_> = (0..4)
        .map(|_| {
            let busy = busy.clone();
            std::thread::spawn(move || {
                for _ in 0..5 {
                    AppConfig::locked(|| {
                        assert!(
                            !busy.swap(true, Ordering::SeqCst),
                            "duas gravações ao mesmo tempo"
                        );
                        std::thread::sleep(std::time::Duration::from_millis(2));
                        busy.store(false, Ordering::SeqCst);
                    });
                }
            })
        })
        .collect();
    for w in workers {
        w.join().unwrap();
    }
}

#[test]
fn ids_survive_page_removal() {
    let mut cfg = AppConfig::default();
    cfg.profiles[0].add_page("B");
    cfg.profiles[0].add_page("C");
    cfg.profiles[0].pages.remove(1);
    cfg.profiles[0].add_page("D");
    let ids: Vec<u64> = cfg.profiles[0].pages.iter().map(|p| p.id).collect();
    assert_eq!(ids, vec![1, 3, 4]);
    assert_eq!(cfg.profiles[0].page_index(3), Some(1));
}

#[test]
fn save_is_atomic_and_leaves_no_temp_file() {
    let dir = std::env::temp_dir().join(format!("akp_cfg_{}", std::process::id()));
    let path = dir.join("config.json");
    AppConfig::default().save_to(&path).unwrap();
    let mut second = AppConfig::default();
    second.profiles[0].name = "novo".into();
    second.save_to(&path).unwrap();
    let back: AppConfig = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(back.profiles[0].name, "novo");
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn removing_a_page_disables_actions_that_pointed_to_it() {
    let mut cfg = AppConfig::default();
    cfg.profiles[0].add_page("B");
    cfg.profiles[0].pages[0].buttons[0].action = ButtonAction::SwitchPage { page: 2 };
    cfg.profiles[0].pages[0].buttons[1].long_press_action =
        Some(ButtonAction::SwitchPage { page: 2 });
    cfg.profiles[0].pages[0].buttons[2].action = ButtonAction::SwitchPage { page: 1 };
    cfg.profiles[0].active_page = 1;
    assert!(cfg.profiles[0].remove_page(1));
    let p = &cfg.profiles[0];
    assert_eq!(p.pages[0].buttons[0].action, ButtonAction::None);
    assert_eq!(p.pages[0].buttons[1].long_press_action, None);
    assert_eq!(
        p.pages[0].buttons[2].action,
        ButtonAction::SwitchPage { page: 1 }
    );
    assert_eq!(p.active_page, 0);
}

#[test]
fn adopting_the_disk_navigation_follows_ids_not_positions() {
    let mut editor = AppConfig::default();
    editor.profiles[0].add_page("B");
    editor.profiles[0].add_page("C");
    let mut disk = editor.clone();
    disk.profiles[0].active_page = 2;
    editor.adopt_active_from(&disk);
    assert_eq!(editor.profiles[0].active_page, 2);

    // página que o editor já removeu: mantém a atual
    disk.profiles[0].pages[2].id = 99;
    editor.profiles[0].active_page = 1;
    editor.adopt_active_from(&disk);
    assert_eq!(editor.profiles[0].active_page, 1);
}

#[test]
fn new_actions_are_saved_with_kebab_case_tags_and_load_back() {
    let action = ButtonAction::MultiAction {
        steps: vec![
            ButtonAction::TypeText { text: "oi".into() },
            ButtonAction::Delay { ms: 250 },
            ButtonAction::NextPage,
            ButtonAction::PreviousPage,
        ],
    };
    let json = serde_json::to_string(&action).unwrap();
    for tag in [
        "multi-action",
        "type-text",
        "delay",
        "next-page",
        "previous-page",
    ] {
        assert!(
            json.contains(&format!(r#""type":"{tag}""#)),
            "{tag} em {json}"
        );
    }
    assert_eq!(serde_json::from_str::<ButtonAction>(&json).unwrap(), action);
}

#[test]
fn a_config_written_before_the_new_actions_still_loads() {
    let old = r#"{"type":"hotkey","keys":["ctrl","c"]}"#;
    assert_eq!(
        serde_json::from_str::<ButtonAction>(old).unwrap(),
        ButtonAction::Hotkey {
            keys: vec!["ctrl".into(), "c".into()]
        }
    );
}

#[test]
fn backup_names_carry_a_timestamp_and_keep_the_config_directory() {
    let path = std::env::temp_dir().join("x").join("config.json");
    let path = path.as_path();
    let name = backup_path(path);
    assert_eq!(name.parent(), path.parent());
    let file = name.file_name().unwrap().to_string_lossy().into_owned();
    assert!(file.starts_with("config.json.bak-"), "{file}");
    assert_ne!(file, "config.json.bak-");
}

#[test]
fn last_page_and_last_profile_cannot_be_removed() {
    let mut cfg = AppConfig::default();
    assert!(!cfg.profiles[0].remove_page(0));
    assert!(!cfg.remove_profile(0));
}

#[test]
fn move_page_keeps_the_active_page_selected() {
    let mut cfg = AppConfig::default();
    cfg.profiles[0].add_page("B");
    cfg.profiles[0].add_page("C");
    cfg.profiles[0].active_page = 0;
    assert_eq!(cfg.profiles[0].move_page(0, 1), Some(1));
    assert_eq!(cfg.profiles[0].active_page, 1);
    assert_eq!(cfg.profiles[0].pages[1].id, 1);
    assert_eq!(cfg.profiles[0].move_page(2, 1), None);
    assert_eq!(cfg.profiles[0].move_page(0, -1), None);
}

#[test]
fn removing_a_profile_adjusts_the_active_one_and_dangling_actions() {
    let mut cfg = AppConfig::default();
    cfg.add_profile("B");
    cfg.add_profile("C");
    cfg.active_profile = 2;
    cfg.profiles[2].pages[0].buttons[0].action = ButtonAction::SwitchProfile { profile: 2 };
    cfg.profiles[2].pages[0].buttons[1].action = ButtonAction::SwitchProfile { profile: 1 };
    assert!(cfg.remove_profile(1));
    assert_eq!(cfg.active_profile, 1);
    assert_eq!(cfg.page().buttons[0].action, ButtonAction::None); // apontava para o perfil removido (id 2)
    assert_eq!(
        cfg.page().buttons[1].action,
        ButtonAction::SwitchProfile { profile: 1 }
    ); // perfil que continua existindo
}

#[test]
fn config_saved_before_brightness_existed_keeps_full_brightness() {
    let json = r#"{"theme":"light","accent":[1,2,3]}"#;
    let ui: UiSettings = serde_json::from_str(json).unwrap();
    assert_eq!(ui.brightness, crate::usb::DEFAULT_BRIGHTNESS);
    assert_eq!(ui.theme, Theme::Light);
}

#[test]
fn brightness_above_the_maximum_is_clamped_on_load() {
    let mut cfg = AppConfig::default();
    cfg.ui.brightness = 250;
    assert_eq!(cfg.sanitized().ui.brightness, crate::usb::MAX_BRIGHTNESS);
}

#[test]
fn old_config_without_ui_settings_gets_the_defaults() {
    let mut value = serde_json::to_value(AppConfig::default()).unwrap();
    value.as_object_mut().unwrap().remove("ui");
    let json = value.to_string();
    assert!(!json.contains("\"ui\""));
    let cfg: AppConfig = serde_json::from_str(&json).unwrap();
    assert_eq!(cfg.ui, UiSettings::default());
}

#[test]
fn old_ui_settings_get_normal_size_and_motion() {
    let ui: UiSettings = serde_json::from_str(
        r#"{"theme":"dark","accent":[0,229,255],"brightness":100,"language":"pt","sleep_minutes":0}"#,
    )
    .unwrap();
    assert_eq!(ui.ui_scale, 100);
    assert!(!ui.reduce_motion);
    let contrast: UiSettings =
        serde_json::from_str(r#"{"theme":"high-contrast","accent":[0,0,0]}"#).unwrap();
    assert_eq!(contrast.theme, Theme::HighContrast);
}

#[test]
fn parses_action_with_defaults() {
    let a: ButtonAction =
        serde_json::from_str(r#"{"type":"http-webhook","url":"http://x"}"#).unwrap();
    assert_eq!(
        a,
        ButtonAction::HttpWebhook {
            url: "http://x".into(),
            method: "GET".into(),
            body: None
        }
    );
}

#[test]
fn default_long_press_is_500ms() {
    let b: ButtonConfig = serde_json::from_str(
        &serde_json::to_string(&ButtonConfig::blank())
            .unwrap()
            .replace("\"longPressThresholdMs\":500,", ""),
    )
    .unwrap();
    assert_eq!(b.long_press_threshold_ms, 500);
}

#[test]
fn new_buttons_are_black() {
    assert_eq!(
        ButtonConfig::blank().appearance.background,
        RGBAColor {
            r: 0,
            g: 0,
            b: 0,
            a: 255
        }
    );
}

#[test]
fn legacy_gray_background_is_migrated_to_black_and_other_colors_are_kept() {
    let mut cfg = AppConfig::default();
    let red = RGBAColor {
        r: 200,
        g: 10,
        b: 10,
        a: 255,
    };
    let buttons = &mut cfg.page_mut().buttons;
    buttons[0].appearance.background = RGBAColor {
        r: 30,
        g: 30,
        b: 30,
        a: 255,
    };
    buttons[1].appearance.background = red;
    let cfg = cfg.sanitized();
    assert_eq!(
        cfg.page().buttons[0].appearance.background,
        BLANK_BACKGROUND
    );
    assert_eq!(cfg.page().buttons[1].appearance.background, red);
}

#[test]
fn the_old_folder_is_copied_once_and_never_over_a_new_one() {
    let root = std::env::temp_dir().join(format!("keyforge-migrate-{}", std::process::id()));
    let (old, new) = (root.join("AJazz/AKP153E"), root.join("Keyforge"));
    std::fs::create_dir_all(old.join("icons")).unwrap();
    std::fs::write(old.join("config.json"), "{\"antiga\":1}").unwrap();
    std::fs::write(old.join("icons/a.png"), "png").unwrap();
    assert!(super::migrate::migrate_dir(&old, &new).is_some());
    assert_eq!(
        std::fs::read_to_string(new.join("icons/a.png")).unwrap(),
        "png"
    );
    assert!(
        old.join("config.json").is_file(),
        "a antiga fica como cópia"
    );
    // Já existe a nova: nada é copiado por cima.
    std::fs::write(new.join("config.json"), "{\"nova\":1}").unwrap();
    assert!(super::migrate::migrate_dir(&old, &new).is_none());
    assert_eq!(
        std::fs::read_to_string(new.join("config.json")).unwrap(),
        "{\"nova\":1}"
    );
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn a_15_key_page_on_a_6_key_device_becomes_3_pages_without_losing_buttons() {
    let mut page = Page::new("Live", 3, 5);
    for (i, b) in page.buttons.iter_mut().enumerate() {
        b.appearance.text = format!("b{i}");
    }
    let parts = page.split_for(6, 2, 3);
    assert_eq!(parts.len(), 3);
    assert_eq!(parts[0].id, page.id);
    assert_eq!(parts[2].name, "Live (3)");
    assert!(parts
        .iter()
        .all(|p| p.buttons.len() == 6 && p.rows * p.cols == 6));
    let texts: Vec<&str> = parts
        .iter()
        .flat_map(|p| &p.buttons)
        .map(|b| b.appearance.text.as_str())
        .filter(|t| !t.is_empty())
        .collect();
    let expected: Vec<String> = (0..15).map(|i| format!("b{i}")).collect();
    assert_eq!(texts, expected);
    assert_eq!(page.split_for(15, 3, 5), vec![page.clone()]);
}

#[test]
fn a_v2_config_opens_as_the_akp153e_and_is_backed_up_once() {
    let dir = std::env::temp_dir().join(format!("keyforge-v2-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("config.json");
    let mut old = serde_json::to_value(AppConfig::default()).unwrap();
    old["schema_version"] = 2.into();
    for page in old["profiles"][0]["pages"].as_array_mut().unwrap() {
        page.as_object_mut().unwrap().remove("model");
    }
    let text = old.to_string();
    let cfg: AppConfig = serde_json::from_str(&text).unwrap();
    let cfg = cfg.backed_up(&path, &text).sanitized();
    assert_eq!(cfg.schema_version, SCHEMA_VERSION);
    assert_eq!(cfg.page().model, DEFAULT_MODEL);
    let backup = dir.join("config.v2.bak.json");
    assert_eq!(std::fs::read_to_string(&backup).unwrap(), text);
    // Segunda abertura: o backup original fica intacto.
    let again: AppConfig = serde_json::from_str("{\"profiles\":[]}").unwrap();
    again.backed_up(&path, "outro");
    assert_eq!(std::fs::read_to_string(&backup).unwrap(), text);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_newer_config_is_never_written_by_an_older_keyforge() {
    let cfg = AppConfig {
        schema_version: SCHEMA_VERSION + 1,
        ..AppConfig::default()
    }
    .sanitized();
    assert_eq!(cfg.schema_version, SCHEMA_VERSION + 1);
    let dir = std::env::temp_dir().join(format!("keyforge-newer-{}", std::process::id()));
    let path = dir.join("config.json");
    assert!(cfg.save_to(&path).is_err());
    assert!(!path.exists());
    let _ = std::fs::remove_dir_all(&dir);
}

/// Confere uma cópia de uma config real: `AKP_CONFIG_COPY=<arquivo> cargo test real_config -- --ignored`.
#[test]
#[ignore]
fn real_config_copy_migrates_without_changing_buttons() {
    let path = std::env::var("AKP_CONFIG_COPY").expect("AKP_CONFIG_COPY");
    let text = std::fs::read_to_string(path).unwrap();
    let before: AppConfig = serde_json::from_str(&text).unwrap();
    let after = before.clone().sanitized();
    let saved: AppConfig = serde_json::from_str(&serde_json::to_string(&after).unwrap()).unwrap();
    assert_eq!(saved, after);
    for (old, new) in before.profiles.iter().zip(&after.profiles) {
        for (a, b) in old.pages.iter().zip(&new.pages) {
            assert_eq!(a.buttons, b.buttons);
            assert_eq!(b.model, DEFAULT_MODEL);
        }
    }
}

#[test]
fn an_old_open_site_becomes_open_url_even_inside_a_multi_action() {
    let site = |opener: &str| ButtonAction::LaunchApp {
        path: opener.into(),
        args: vec!["https://github.com".into()],
    };
    let mut cfg = AppConfig {
        schema_version: 3,
        ..AppConfig::default()
    };
    let b = &mut cfg.profiles[0].pages[0].buttons;
    b[0].action = site("xdg-open");
    b[1].action = ButtonAction::MultiAction {
        steps: vec![site("explorer")],
    };
    // Um programa qualquer com uma URL de argumento continua sendo um app.
    b[2].action = ButtonAction::LaunchApp {
        path: "firefox".into(),
        args: vec!["https://a.com".into()],
    };
    let cfg = cfg.sanitized();
    let b = &cfg.page().buttons;
    let open = ButtonAction::OpenUrl {
        url: "https://github.com".into(),
    };
    assert_eq!(b[0].action, open);
    assert_eq!(b[1].action, ButtonAction::MultiAction { steps: vec![open] });
    assert!(matches!(b[2].action, ButtonAction::LaunchApp { .. }));
}

#[test]
fn a_folder_comes_with_a_back_key_and_next_page_skips_it() {
    let mut cfg = AppConfig::default();
    let p = &mut cfg.profiles[0];
    p.add_page("B");
    let home = p.pages[0].id;
    let folder = p.add_folder("Pasta", home, "Voltar");
    let f = &p.pages[p.page_index(folder).unwrap()];
    assert!(f.folder);
    assert_eq!(f.buttons[0].action, ButtonAction::SwitchPage { page: home });
    assert_eq!(f.buttons[0].appearance.text, "Voltar");
    // Páginas: [Page 1, B, Pasta]. Da B para a frente volta à primeira, pulando a pasta.
    p.active_page = 1;
    assert_eq!(p.step_page(true), 0);
    p.active_page = 0;
    assert_eq!(p.step_page(false), 1);
    // Dentro da pasta, "próxima" sai dela para uma página comum.
    p.active_page = 2;
    assert!(!p.pages[p.step_page(true)].folder);
    // Uma config antiga (sem o campo) lê como página comum e não grava o campo à toa.
    let json = serde_json::to_string(&AppConfig::default()).unwrap();
    assert!(!json.contains("folder"));
}

fn bank(name: &str, sounds: &[&str]) -> ButtonConfig {
    let mut b = ButtonConfig::blank();
    b.action = ButtonAction::SoundBank {
        name: name.into(),
        sounds: sounds.iter().map(|s| s.to_string()).collect(),
    };
    b
}

#[test]
fn sound_banks_come_from_every_page_and_skip_empty_ones() {
    let mut cfg = AppConfig::default();
    cfg.page_mut().buttons[0] = bank("Risos", &["/a.ogg", "/b.ogg"]);
    cfg.page_mut().buttons[1] = bank("", &["/sem-nome.ogg"]);
    cfg.page_mut().buttons[2] = bank("Vazio", &[]);
    cfg.add_profile("Outro");
    cfg.profiles[1].pages[0].buttons[0] = bank("Vinhetas", &["/v.ogg"]);
    let banks = cfg.sound_banks();
    assert_eq!(banks.keys().collect::<Vec<_>>(), ["Risos", "Vinhetas"]);
    assert_eq!(banks["Risos"], ["/a.ogg", "/b.ogg"]);
}

#[test]
fn plays_sound_bank_looks_inside_steps_and_gestures() {
    let play = ButtonAction::PlaySoundBank {
        bank: "Risos".into(),
        index: 0,
        volume: 1.0,
    };
    assert!(play.plays_sound_bank());
    assert!(ButtonAction::MultiAction {
        steps: vec![ButtonAction::Delay { ms: 1 }, play.clone()],
    }
    .plays_sound_bank());
    assert!(ButtonAction::PressHold {
        tap: Box::new(ButtonAction::None),
        hold: Box::new(play.clone()),
        threshold_ms: 500,
    }
    .plays_sound_bank());
    assert!(ButtonAction::DoubleTap {
        action: Box::new(play),
        window_ms: 300,
    }
    .plays_sound_bank());
    assert!(!ButtonAction::PlaySound {
        path: "/a.ogg".into()
    }
    .plays_sound_bank());
}

#[test]
fn removing_an_earlier_page_keeps_the_open_one() {
    let mut cfg = AppConfig::default();
    cfg.profiles[0].add_page("B");
    cfg.profiles[0].add_page("C");
    cfg.profiles[0].active_page = 1;
    assert!(cfg.profiles[0].remove_page(0));
    assert_eq!(cfg.page().name, "B");
}

#[test]
fn moving_a_page_skips_folders_and_the_last_real_page_stays() {
    let mut cfg = AppConfig::default();
    let p = &mut cfg.profiles[0];
    let first = p.pages[0].id;
    p.add_folder("F", first, "Voltar");
    assert!(!p.can_remove_page(0), "sobraria só a pasta");
    assert!(p.can_remove_page(1));
    assert_eq!(p.page_neighbor(0, 1), None);
    p.add_page("C");
    assert_eq!(p.move_page(0, 1), Some(2));
    assert_eq!(p.page_neighbor(1, 1), None, "pasta não é aba");
}

#[test]
fn copies_get_their_own_ids_and_open() {
    let mut cfg = AppConfig::default();
    cfg.profiles[0].auto_app = Some("obs".into());
    cfg.profiles[0].add_page("B");
    cfg.profiles[0].duplicate_page(0, "A2");
    let p = &cfg.profiles[0];
    assert_eq!((p.active_page, p.pages[1].name.as_str()), (1, "A2"));
    let ids: std::collections::HashSet<u64> = p.pages.iter().map(|p| p.id).collect();
    assert_eq!(ids.len(), 3);
    cfg.duplicate_profile(0, "P2");
    assert_eq!(cfg.active_profile, 1);
    assert_ne!(cfg.profiles[0].id, cfg.profiles[1].id);
    assert_eq!(cfg.profiles[1].auto_app, None);
}
