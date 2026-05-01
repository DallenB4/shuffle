use std::{thread, time::Duration};

#[derive(Clone, Copy)]
pub enum Pacing {
    Fast,
    Standard,
    Dramatic,
    PhaseShift,
}

impl Pacing {
    pub fn ms(&self) -> u64 {
        match self {
            Pacing::Fast => 100,
            Pacing::Standard => 200,
            Pacing::Dramatic => 500,
            Pacing::PhaseShift => 1000,
        }
    }
}

pub fn delay(pacing: Pacing) {
    let ms = pacing.ms();
    if ms > 0 {
        thread::sleep(Duration::from_millis(ms));
    }
}
