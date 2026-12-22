//! Clique duplo. Numa tecla que tem essa ação, um toque só vale como simples depois que a janela do
//! segundo passa: agir já no primeiro faria as duas ações a cada clique duplo. As outras teclas não
//! esperam nada.
use super::runtime::{lock, SharedState};
use std::time::{Duration, Instant};

/// Um toque simples à espera do segundo.
pub(super) struct PendingTap {
    pub index: usize,
    pub held: Duration,
    due: Instant,
    /// Perfil e página do toque: se mudarem enquanto ele espera, a tecla já é outra.
    place: (u64, u64),
}

/// O que fazer com uma tecla solta.
#[derive(Debug, PartialEq)]
pub(super) enum Tap {
    /// Agir agora; `true` = clique duplo.
    Now(bool),
    /// Guardado: pode vir o segundo toque.
    Wait,
}

#[derive(Default)]
pub(super) struct Taps(Option<PendingTap>);

fn place(state: &SharedState) -> (u64, u64) {
    let sh = lock(state);
    let profile = &sh.cfg.profiles[sh.cfg.active_profile.min(sh.cfg.profiles.len() - 1)];
    (profile.id, sh.cfg.page().id)
}

impl Taps {
    /// Tecla `index` solta em `now`, depois de `held` apertada.
    pub fn released(
        &mut self,
        state: &SharedState,
        index: usize,
        held: Duration,
        now: Instant,
    ) -> Tap {
        let second = self
            .0
            .take_if(|p| p.index == index)
            .is_some_and(|p| now < p.due && p.place == place(state));
        let (window, long) = {
            let sh = lock(state);
            let Some(b) = sh.cfg.page().buttons.get(index) else {
                return Tap::Now(false);
            };
            if b.double_tap_action.is_none() {
                return Tap::Now(false);
            }
            (
                Duration::from_millis(b.double_tap_window_ms),
                b.long_press_action.is_some()
                    && held >= Duration::from_millis(b.long_press_threshold_ms),
            )
        };
        if second || long {
            return Tap::Now(second);
        }
        self.0 = Some(PendingTap {
            index,
            held,
            due: now + window,
            place: place(state),
        });
        Tap::Wait
    }

    /// Quando o toque guardado vira simples.
    pub fn due(&self) -> Option<Instant> {
        self.0.as_ref().map(|p| p.due)
    }

    /// O toque guardado que deve agir agora: a janela passou, ou outra tecla (`pressed`) foi apertada
    /// e a ordem dos toques precisa valer. `None` também se a página mudou (o toque é descartado).
    pub fn take_ready(
        &mut self,
        state: &SharedState,
        now: Instant,
        pressed: Option<usize>,
    ) -> Option<PendingTap> {
        let ready = self
            .0
            .take_if(|p| now >= p.due || pressed.is_some_and(|i| i != p.index))?;
        (ready.place == place(state)).then_some(ready)
    }

    pub fn clear(&mut self) {
        self.0 = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::schema::{AppConfig, ButtonAction};

    const SHORT: Duration = Duration::from_millis(50);

    /// Tecla 0 com clique duplo (janela de 300 ms); tecla 1 sem.
    fn state() -> SharedState {
        let mut cfg = AppConfig::default();
        let b = &mut cfg.page_mut().buttons[0];
        b.double_tap_action = Some(ButtonAction::NextPage);
        b.double_tap_window_ms = 300;
        super::super::runtime::new_state(cfg, 85)
    }

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    #[test]
    fn a_key_without_double_tap_acts_at_once() {
        let (st, mut taps) = (state(), Taps::default());
        let now = Instant::now();
        assert_eq!(taps.released(&st, 1, SHORT, now), Tap::Now(false));
        assert!(taps.due().is_none());
    }

    #[test]
    fn two_quick_taps_are_one_double_tap_and_no_single() {
        let (st, mut taps) = (state(), Taps::default());
        let now = Instant::now();
        assert_eq!(taps.released(&st, 0, SHORT, now), Tap::Wait);
        assert!(taps.take_ready(&st, now + ms(100), Some(0)).is_none());
        assert_eq!(taps.released(&st, 0, SHORT, now + ms(200)), Tap::Now(true));
        assert!(taps.take_ready(&st, now + ms(900), None).is_none());
    }

    #[test]
    fn a_lone_tap_acts_after_the_window_or_before_another_key() {
        let (st, mut taps) = (state(), Taps::default());
        let now = Instant::now();
        taps.released(&st, 0, SHORT, now);
        assert_eq!(taps.due(), Some(now + ms(300)));
        assert_eq!(
            taps.take_ready(&st, now + ms(300), None).map(|p| p.index),
            Some(0)
        );
        taps.released(&st, 0, SHORT, now);
        assert!(taps.take_ready(&st, now + ms(10), Some(1)).is_some());
    }

    #[test]
    fn a_tap_is_dropped_when_the_page_changes_under_it() {
        let (st, mut taps) = (state(), Taps::default());
        let now = Instant::now();
        taps.released(&st, 0, SHORT, now);
        {
            let mut sh = lock(&st);
            sh.cfg.profiles[0].add_page("B");
            sh.cfg.profiles[0].active_page = 1;
        }
        assert!(taps.take_ready(&st, now + ms(400), None).is_none());
        assert!(taps.due().is_none());
    }

    #[test]
    fn a_long_press_does_not_wait_for_a_second_tap() {
        let (st, mut taps) = (state(), Taps::default());
        lock(&st).cfg.page_mut().buttons[0].long_press_action = Some(ButtonAction::PreviousPage);
        assert_eq!(
            taps.released(&st, 0, ms(800), Instant::now()),
            Tap::Now(false)
        );
    }

    /// Página ativa depois de apertar e soltar a tecla 0 `taps` vezes pelo laço do serviço.
    fn page_after(taps: usize) -> usize {
        let mut cfg = AppConfig::default();
        for name in ["B", "C"] {
            cfg.profiles[0].add_page(name);
        }
        // Um toque vai à página seguinte (B); o clique duplo, à anterior (C).
        let b = &mut cfg.page_mut().buttons[0];
        b.action = ButtonAction::NextPage;
        b.double_tap_action = Some(ButtonAction::PreviousPage);
        b.double_tap_window_ms = 400;
        let state = super::super::runtime::new_state(cfg, 85);
        let (events, rx_events) = std::sync::mpsc::channel();
        let (tx, _frames) = std::sync::mpsc::channel();
        let exec = crate::engine::actions::Executor::new(tokio::runtime::Handle::current());
        super::super::runtime::spawn(state.clone(), tx, rx_events, exec);
        for _ in 0..taps {
            for pressed in [true, false] {
                let event = crate::usb::UsbEvent::Key { index: 0, pressed };
                events.send(event).unwrap();
            }
        }
        std::thread::sleep(ms(150));
        let early = lock(&state).cfg.profiles[0].active_page;
        if taps == 1 {
            assert_eq!(early, 0, "o toque simples espera a janela do segundo");
        }
        std::thread::sleep(ms(600));
        let page = lock(&state).cfg.profiles[0].active_page;
        page
    }

    #[tokio::test]
    async fn the_service_loop_runs_the_single_or_the_double_action_never_both() {
        assert_eq!(page_after(1), 1);
        assert_eq!(page_after(2), 2);
    }
}
