use std::time::{SystemTime, UNIX_EPOCH};

pub struct Rng {
    pub state: u64
}

impl Rng {
    pub fn next(&mut self) -> u64 {
        self.state ^= self.state << 13;
        self.state ^= self.state << 7;
        self.state ^= self.state << 17;
        self.state
    }

    pub fn next_range(&mut self, min: usize, max: usize) -> usize {
        let range = (max - min + 1) as u64;
        if range == 0 { return min }
        (self.next() % range) as usize + min
    }

    pub fn new() -> Self {
        Self {
            state: SystemTime::now()
            .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos() as u64
        }
    }
}
