use std::time::{Duration, Instant};

#[derive(Debug)]
pub struct Clock {
    start: Instant,
}

impl Clock {
    pub fn new(&self) -> Self {
        Self {
            start: Instant::now(),
        }
    }

    pub fn to_ms(&self) -> u64 {
        self.start.elapsed().as_micros() as u64
    }

    pub fn to_ns(&self) -> u64 {
        self.start.elapsed().as_nanos() as u64
    }

    pub fn ms_to_duration(ms: u64) -> Duration {
        Duration::from_micros(ms)
    }
}
