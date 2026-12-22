use super::*;

/// Quadros de tecla enviados (a tela lateral vai à parte, em `UsbCmd::Side`).
fn key_frames(rx: &std::sync::mpsc::Receiver<UsbCmd>) -> usize {
    rx.try_iter()
        .filter(|c| matches!(c, UsbCmd::Frame { .. }))
        .count()
}
use std::sync::mpsc::channel;

fn two_page_state(action: ButtonAction, long: Option<ButtonAction>) -> Shared {
    let mut cfg = AppConfig::default();
    cfg.profiles[0].add_page("Page 2");
    let b = &mut cfg.page_mut().buttons[0];
    b.action = action;
    b.long_press_action = long;
    Shared {
        cfg,
        connected: true,
        service_running: true,
        icon_px: 85,
        drops: Default::default(),
        recent_drops: 0,
        absence: Default::default(),
        mixer: None,
        recent_apps: Vec::new(),
        obs: crate::obs::ObsState::default(),
        sleep: crate::service::sleep::SleepState::default(),
        live: crate::platform::live::Live::default(),
    }
}

#[tokio::test]
async fn short_press_runs_normal_action_and_redraws() {
    let (tx, rx) = channel();
    let exec = Executor::new(tokio::runtime::Handle::current());
    let mut sh = two_page_state(ButtonAction::SwitchPage { page: 2 }, None);
    trigger(&mut sh, &tx, &exec, 0, Duration::from_millis(50), false);
    assert_eq!(sh.cfg.profiles[0].active_page, 1);
    assert_eq!(key_frames(&rx), 15);
}

#[tokio::test]
async fn long_press_uses_long_action_only_past_threshold() {
    let (tx, _rx) = channel();
    let exec = Executor::new(tokio::runtime::Handle::current());
    let mut sh = two_page_state(
        ButtonAction::None,
        Some(ButtonAction::SwitchPage { page: 2 }),
    );
    trigger(&mut sh, &tx, &exec, 0, Duration::from_millis(100), false);
    assert_eq!(sh.cfg.profiles[0].active_page, 0);
    trigger(&mut sh, &tx, &exec, 0, Duration::from_millis(600), false);
    assert_eq!(sh.cfg.profiles[0].active_page, 1);
}

#[tokio::test]
async fn toggle_with_page_switch_redraws_once() {
    let (tx, rx) = channel();
    let exec = Executor::new(tokio::runtime::Handle::current());
    let mut sh = two_page_state(ButtonAction::SwitchPage { page: 2 }, None);
    sh.cfg.page_mut().buttons[0].toggled_appearance = Some(ButtonConfig::blank().appearance);
    trigger(&mut sh, &tx, &exec, 0, Duration::ZERO, false);
    assert_eq!(key_frames(&rx), 15);
}

#[tokio::test]
async fn toggle_without_page_change_still_redraws() {
    let (tx, rx) = channel();
    let exec = Executor::new(tokio::runtime::Handle::current());
    let mut sh = two_page_state(ButtonAction::SwitchPage { page: 9 }, None);
    sh.cfg.page_mut().buttons[0].toggled_appearance = Some(ButtonConfig::blank().appearance);
    trigger(&mut sh, &tx, &exec, 0, Duration::ZERO, false);
    assert!(sh.cfg.page().buttons[0].toggle_state);
    assert_eq!(key_frames(&rx), 15);
}

#[tokio::test]
async fn out_of_range_page_is_ignored() {
    let (tx, rx) = channel();
    let exec = Executor::new(tokio::runtime::Handle::current());
    let mut sh = two_page_state(ButtonAction::SwitchPage { page: 9 }, None);
    trigger(&mut sh, &tx, &exec, 0, Duration::ZERO, false);
    assert_eq!(sh.cfg.profiles[0].active_page, 0);
    assert_eq!(key_frames(&rx), 0);
}

#[tokio::test]
async fn open_mixer_action_asks_the_service_to_open_it() {
    let (tx, rx) = channel();
    let exec = Executor::new(tokio::runtime::Handle::current());
    let mut sh = two_page_state(ButtonAction::OpenMixer, None);
    let followup = trigger_locked(&mut sh, &exec, 0, Duration::ZERO, false);
    assert_eq!(followup.mixer_home(), Some(0));
    followup.run(&tx);
    assert_eq!(key_frames(&rx), 0);
    assert_eq!(sh.cfg.profiles[0].active_page, 0);
}

#[tokio::test]
async fn next_and_previous_page_wrap_around() {
    let (tx, rx) = channel();
    let exec = Executor::new(tokio::runtime::Handle::current());
    let mut sh = two_page_state(ButtonAction::NextPage, Some(ButtonAction::PreviousPage));
    // A tecla age na página atual, então as duas páginas precisam ter a mesma ação.
    for page in &mut sh.cfg.profiles[0].pages {
        page.buttons[0].action = ButtonAction::NextPage;
        page.buttons[0].long_press_action = Some(ButtonAction::PreviousPage);
    }
    trigger(&mut sh, &tx, &exec, 0, Duration::ZERO, false);
    assert_eq!(sh.cfg.profiles[0].active_page, 1);
    trigger(&mut sh, &tx, &exec, 0, Duration::ZERO, false);
    assert_eq!(
        sh.cfg.profiles[0].active_page, 0,
        "depois da última volta à primeira"
    );
    trigger(&mut sh, &tx, &exec, 0, Duration::from_secs(5), false);
    assert_eq!(
        sh.cfg.profiles[0].active_page, 1,
        "antes da primeira vai à última"
    );
    assert_eq!(key_frames(&rx), 45, "cada troca redesenha as 15 teclas");
}

#[tokio::test]
async fn next_page_does_nothing_in_a_single_page_profile() {
    let (tx, rx) = channel();
    let exec = Executor::new(tokio::runtime::Handle::current());
    let mut sh = two_page_state(ButtonAction::NextPage, None);
    sh.cfg.profiles[0].pages.truncate(1);
    trigger(&mut sh, &tx, &exec, 0, Duration::ZERO, false);
    assert_eq!(sh.cfg.profiles[0].active_page, 0);
    assert_eq!(key_frames(&rx), 0);
}

#[tokio::test]
async fn second_tap_of_a_two_state_key_runs_its_toggled_action() {
    let (tx, _rx) = channel();
    let exec = Executor::new(tokio::runtime::Handle::current());
    let mut sh = two_page_state(ButtonAction::None, None);
    let key = &mut sh.cfg.page_mut().buttons[0];
    key.toggled_appearance = Some(ButtonConfig::blank().appearance);
    key.toggled_action = Some(ButtonAction::SwitchPage { page: 2 });
    trigger(&mut sh, &tx, &exec, 0, Duration::ZERO, false);
    assert_eq!(
        sh.cfg.profiles[0].active_page, 0,
        "o primeiro toque usa a ação normal"
    );
    trigger(&mut sh, &tx, &exec, 0, Duration::ZERO, false);
    assert_eq!(
        sh.cfg.profiles[0].active_page, 1,
        "o segundo usa a do estado ligado"
    );
}

#[test]
fn brightness_steps_stay_between_the_useful_minimum_and_the_maximum() {
    assert_eq!(stepped_brightness(50, 10), 60);
    assert_eq!(stepped_brightness(95, 10), 100);
    assert_eq!(stepped_brightness(10, -10), MIN_BRIGHTNESS);
    assert_eq!(stepped_brightness(100, -300), MIN_BRIGHTNESS);
}

#[tokio::test]
async fn a_brightness_key_changes_the_device_and_not_the_page() {
    let (tx, rx) = channel();
    let exec = Executor::new(tokio::runtime::Handle::current());
    let mut sh = two_page_state(ButtonAction::Brightness { delta: -30 }, None);
    sh.cfg.ui.brightness = 80;
    trigger(&mut sh, &tx, &exec, 0, Duration::ZERO, false);
    assert_eq!(sh.cfg.ui.brightness, 50);
    let sent: Vec<UsbCmd> = rx.try_iter().collect();
    assert!(matches!(sent.as_slice(), [UsbCmd::Brightness(50)]));
}

#[test]
fn only_clock_keys_are_redrawn_on_the_minute() {
    let (tx, rx) = channel();
    let state = Arc::new(Mutex::new(two_page_state(ButtonAction::None, None)));
    assert!(!has_clock(&state));
    lock(&state).cfg.page_mut().buttons[3].action = ButtonAction::Clock;
    assert!(has_clock(&state));
    redraw_clocks(&state, &tx);
    let sent: Vec<UsbCmd> = rx.try_iter().collect();
    assert!(matches!(sent.as_slice(), [UsbCmd::Frame { index: 3, .. }]));
    assert!(until_next_minute() <= Duration::from_secs(60) + CLOCK_SLACK);
}

#[tokio::test]
async fn a_long_press_with_its_own_action_does_not_flip_a_two_state_key() {
    let (tx, _rx) = channel();
    let exec = Executor::new(tokio::runtime::Handle::current());
    let mut sh = two_page_state(
        ButtonAction::None,
        Some(ButtonAction::SwitchPage { page: 2 }),
    );
    sh.cfg.page_mut().buttons[0].toggled_appearance = Some(ButtonConfig::blank().appearance);
    trigger(&mut sh, &tx, &exec, 0, Duration::from_secs(1), false);
    assert_eq!(sh.cfg.profiles[0].active_page, 1, "a ação longa rodou");
    assert!(!sh.cfg.profiles[0].pages[0].buttons[0].toggle_state);
    // Sem ação longa, segurar ainda conta como toque e alterna.
    sh.cfg.profiles[0].active_page = 0;
    sh.cfg.page_mut().buttons[0].long_press_action = None;
    trigger(&mut sh, &tx, &exec, 0, Duration::from_secs(1), false);
    assert!(sh.cfg.page().buttons[0].toggle_state);
}

#[tokio::test]
async fn a_key_press_waits_for_a_drawing_in_progress() {
    let (tx, rx) = channel();
    let exec = Executor::new(tokio::runtime::Handle::current());
    let state = Arc::new(Mutex::new(two_page_state(
        ButtonAction::SwitchPage { page: 2 },
        None,
    )));
    let (pressed_tx, pressed_rx) = channel();
    let pressed = std::thread::spawn({
        let (state, tx) = (state.clone(), tx.clone());
        move || {
            // Espera o desenho abaixo já estar em andamento.
            pressed_rx.recv().unwrap();
            press(&state, &tx, &exec, 0, Duration::ZERO, false);
        }
    });
    {
        // Um desenho em andamento já soltou o estado, mas ainda segura a ordem dos quadros.
        let _drawing = crate::sync::lock(&DRAW_ORDER);
        pressed_tx.send(()).unwrap();
        std::thread::sleep(Duration::from_millis(100));
        assert_eq!(
            lock(&state).cfg.profiles[0].active_page,
            0,
            "o aperto não pode entrar no meio do desenho"
        );
    }
    pressed.join().unwrap();
    assert_eq!(lock(&state).cfg.profiles[0].active_page, 1);
    assert_eq!(key_frames(&rx), 15);
}

fn mixer_state(opener: usize) -> SharedState {
    let state = Arc::new(Mutex::new(two_page_state(ButtonAction::None, None)));
    lock(&state).mixer = Some(MixerView::new(opener));
    state
}

fn drawn(state: &SharedState, tx: &Sender<UsbCmd>) {
    let snapshot = Snapshot::take(&lock(state));
    snapshot.render(tx);
}

#[test]
fn mixer_draws_everything_once_then_only_what_changes() {
    let (tx, rx) = channel();
    let state = mixer_state(14);
    drawn(&state, &tx);
    assert_eq!(key_frames(&rx), 15);
    drawn(&state, &tx);
    assert_eq!(key_frames(&rx), 0);
}

#[test]
fn a_reconnected_device_gets_the_whole_mixer_again() {
    let (tx, rx) = channel();
    let state = mixer_state(14);
    drawn(&state, &tx);
    key_frames(&rx);
    lock(&state).mixer.as_ref().unwrap().invalidate();
    drawn(&state, &tx);
    assert_eq!(key_frames(&rx), 15);
}

#[test]
fn tapping_the_exit_key_closes_the_mixer_and_restores_the_page() {
    let (tx, rx) = channel();
    let state = mixer_state(14);
    drawn(&state, &tx);
    key_frames(&rx);
    mixer_runtime::key_up(&state, &tx, 14, Duration::ZERO);
    assert!(!mixer_runtime::is_open(&state));
    assert_eq!(key_frames(&rx), 15);
}

#[test]
fn pressing_an_empty_column_does_not_start_a_repeat() {
    let (tx, _rx) = channel();
    let state = mixer_state(14);
    assert!(mixer_runtime::key_down(&state, &tx, 5).is_none());
}

#[test]
fn holding_plus_repeats_only_after_the_delay() {
    use crate::mixer::{MixerApp, MixerData, REPEAT_DELAY};
    use crate::platform::audio::AudioSession;
    let (tx, rx) = channel();
    let state = mixer_state(14);
    let app = MixerApp {
        session: AudioSession {
            key: "teste".into(),
            name: "Teste".into(),
            exe_path: None,
            // Nenhum processo real tem este número, então o Windows não é alterado.
            pids: vec![u32::MAX],
            volume: 0.5,
            muted: false,
            active: true,
        },
        icon_path: None,
    };
    {
        let mut sh = lock(&state);
        let mixer = sh.mixer.as_mut().unwrap();
        let version = mixer.version();
        mixer.update(MixerData { apps: vec![app] }, version);
    }
    drawn(&state, &tx);
    key_frames(&rx);
    let mut hold = mixer_runtime::key_down(&state, &tx, 5).expect("tecla + segura");
    let start = Instant::now();
    mixer_runtime::repeat_if_due(&state, &tx, &mut hold, start);
    let after_press = key_frames(&rx);
    mixer_runtime::repeat_if_due(&state, &tx, &mut hold, start + REPEAT_DELAY);
    assert!(key_frames(&rx) > 0 && after_press > 0);
    assert!(hold.due() > start + REPEAT_DELAY);
}

#[test]
fn a_held_key_sinks_and_comes_back_on_release() {
    let (tx, rx) = channel();
    let state = Arc::new(Mutex::new(two_page_state(ButtonAction::None, None)));
    show_pressed(&state, &tx, 0);
    assert_eq!(key_frames(&rx), 0, "tecla sem ação não afunda");
    lock(&state).cfg.page_mut().buttons[0].action = ButtonAction::Clock;
    show_pressed(&state, &tx, 0);
    redraw_key(&state, &tx, 0);
    let sent: Vec<UsbCmd> = rx.try_iter().collect();
    assert!(
        matches!(
            sent.as_slice(),
            [
                UsbCmd::Frame { index: 0, .. },
                UsbCmd::Frame { index: 0, .. }
            ]
        ),
        "afunda e volta, só a tecla 0"
    );
}

#[test]
fn the_pressed_image_is_smaller_and_framed_in_black() {
    let mut b = ButtonConfig::blank();
    b.appearance.background = crate::config::schema::RGBAColor {
        r: 200,
        g: 0,
        b: 0,
        a: 255,
    };
    let img =
        crate::graphics::renderer::pressed(&crate::graphics::renderer::render_rgba(&b, 100, 100));
    assert_eq!(img.get_pixel(1, 1).0[0], 0, "borda preta");
    assert_eq!(img.get_pixel(50, 50).0[0], 200, "centro com a imagem");
}

#[tokio::test]
async fn a_page_switch_also_redraws_that_pages_side_screen() {
    let (tx, rx) = channel();
    let exec = Executor::new(tokio::runtime::Handle::current());
    let mut sh = two_page_state(ButtonAction::SwitchPage { page: 2 }, None);
    sh.cfg.profiles[0].pages[1].side = SideScreen::PageName;
    trigger(&mut sh, &tx, &exec, 0, Duration::ZERO, false);
    let sides: Vec<SideFrame> = rx
        .try_iter()
        .filter_map(|c| match c {
            UsbCmd::Side(s) => Some(s),
            _ => None,
        })
        .collect();
    assert!(
        matches!(sides.as_slice(), [SideFrame::Strips(_)]),
        "a página 2 mostra o nome"
    );
    sh.cfg.profiles[0].pages[0].buttons[0].action = ButtonAction::None;
    sh.cfg.profiles[0].active_page = 0;
    drawn_page(&sh, &tx);
    assert!(
        rx.try_iter()
            .any(|c| matches!(c, UsbCmd::Side(SideFrame::Clear))),
        "a página 1 apaga"
    );
}

#[test]
fn a_side_clock_counts_as_a_clock() {
    let state = Arc::new(Mutex::new(two_page_state(ButtonAction::None, None)));
    assert!(!has_clock(&state));
    lock(&state).cfg.page_mut().side = SideScreen::Clock;
    assert!(has_clock(&state));
    let (tx, rx) = channel();
    redraw_clocks(&state, &tx);
    assert!(rx
        .try_iter()
        .any(|c| matches!(c, UsbCmd::Side(SideFrame::Strips(_)))));
}

fn drawn_page(sh: &Shared, tx: &Sender<UsbCmd>) {
    Snapshot::take(sh).render(tx);
}

/// Muitos apertos e solturas em sequência pelo laço de verdade do serviço (`spawn`): trocas de
/// página, mixer abrindo e fechando, apertos sem soltura, reconexões. No fim o estado continua
/// válido e o laço termina quando o aparelho some. Curto no CI; longo à mão:
/// `KEYFORGE_SOAK=20000 cargo test the_service_loop_survives -- --ignored --nocapture`.
fn soak(events: usize) {
    let (tx, rx_cmds) = channel::<UsbCmd>();
    let (ev_tx, ev_rx) = channel::<UsbEvent>();
    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(1)
        .enable_all()
        .build()
        .unwrap();
    let exec = Executor::new(rt.handle().clone());
    let mut sh = two_page_state(ButtonAction::SwitchPage { page: 2 }, None);
    sh.cfg.page_mut().buttons[1].action = ButtonAction::NextPage;
    sh.cfg.page_mut().buttons[2].action = ButtonAction::OpenMixer;
    sh.cfg.page_mut().buttons[3].action = ButtonAction::Clock;
    let state = Arc::new(Mutex::new(sh));
    // Esvazia os quadros como o USB faria, para a fila não crescer sem fim.
    let drain = std::thread::spawn(move || rx_cmds.iter().count());
    spawn(state.clone(), tx, ev_rx, exec);
    let mut seed: u64 = 0x2545_F491_4F6C_DD1D;
    for i in 0..events {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        let index = (seed % 18) as usize; // inclui índices fora da grade
        let event = match seed % 23 {
            0 => UsbEvent::Status(i % 2 == 0),
            1..=11 => UsbEvent::Key {
                index,
                pressed: true,
            },
            _ => UsbEvent::Key {
                index,
                pressed: false,
            },
        };
        if ev_tx.send(event).is_err() {
            break;
        }
    }
    let _ = ev_tx.send(UsbEvent::Status(true));
    drop(ev_tx);
    // O laço termina sozinho quando o canal de eventos fecha.
    let deadline = Instant::now() + Duration::from_secs(120);
    while Arc::strong_count(&state) > 1 && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(
        Arc::strong_count(&state),
        1,
        "o laço do serviço não terminou"
    );
    let sh = lock(&state);
    let profile = &sh.cfg.profiles[sh.cfg.active_profile];
    assert!(profile.active_page < profile.pages.len());
    drop(sh);
    drop(state);
    assert!(drain.join().unwrap() > 0);
}

#[test]
fn the_service_loop_survives_a_burst_of_random_key_events() {
    soak(400);
}

#[test]
#[ignore]
fn the_service_loop_survives_a_long_soak() {
    let events = std::env::var("KEYFORGE_SOAK")
        .ok()
        .and_then(|n| n.parse().ok())
        .unwrap_or(20_000);
    let start = Instant::now();
    soak(events);
    println!("{events} eventos em {:?}", start.elapsed());
}
