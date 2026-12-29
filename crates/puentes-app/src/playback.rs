//! Playback position over the precomputed simulation.
use std::time::Instant;

use puentes_core::BATCH_DURATION_S;

#[derive(Debug, Clone)]
pub struct Playback {
    pub time: f64,
    pub playing: bool,
    pub speed: f64,
    /// Time that never loops, for waves that repeat forever.
    pub clock: f64,
    last: Option<Instant>,
}

impl Playback {
    pub fn new() -> Self {
        Self {
            time: 0.0,
            playing: true,
            speed: 1.0,
            clock: 0.0,
            last: None,
        }
    }

    pub fn tick(&mut self, now: Instant) {
        let dt = self
            .last
            .map_or(0.0, |p| now.saturating_duration_since(p).as_secs_f64())
            .min(0.1);
        self.last = Some(now);
        self.time = (self.time + dt * self.speed) % BATCH_DURATION_S;
        self.clock += dt * self.speed;
    }

    pub fn toggle(&mut self) {
        self.playing = !self.playing;
        self.last = None;
    }

    pub fn seek(&mut self, t: f64) {
        self.time = t.clamp(0.0, BATCH_DURATION_S);
    }

    pub fn nudge(&mut self, dt: f64) {
        self.seek(self.time + dt);
        self.clock += dt;
    }

    pub fn restart(&mut self) {
        self.time = 0.0;
    }
}
