//! Quedas da conexão USB. Uma isolada é alguém tirando o cabo; várias em poucos minutos são cabo,
//! porta ou conector com mau contato, e o editor avisa em vez de só deixar no log.
use std::collections::VecDeque;
use std::time::{Duration, Instant};

/// Só contam as quedas deste tempo para cá: sem novas, o aviso some sozinho.
const WINDOW: Duration = Duration::from_secs(5 * 60);
/// A partir de quantas quedas recentes a conexão é instável.
pub const UNSTABLE: u32 = 3;

#[derive(Default)]
pub struct Drops(VecDeque<Instant>);

impl Drops {
    pub fn record(&mut self, now: Instant) {
        self.0.push_back(now);
        self.forget_old(now);
    }

    /// Quedas nos últimos minutos.
    pub fn recent(&mut self, now: Instant) -> u32 {
        self.forget_old(now);
        self.0.len() as u32
    }

    fn forget_old(&mut self, now: Instant) {
        while self
            .0
            .front()
            .is_some_and(|t| now.saturating_duration_since(*t) > WINDOW)
        {
            self.0.pop_front();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_recent_drops_count() {
        let start = Instant::now();
        let mut drops = Drops::default();
        for i in 0..4 {
            drops.record(start + Duration::from_secs(i * 60));
        }
        assert_eq!(drops.recent(start + Duration::from_secs(200)), 4);
        // Aos 7 min, as dos minutos 0 e 1 já saíram da janela de 5.
        assert_eq!(drops.recent(start + Duration::from_secs(7 * 60)), 2);
        assert_eq!(drops.recent(start + Duration::from_secs(3600)), 0);
    }
}
