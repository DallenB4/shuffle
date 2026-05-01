use std::{thread, time::Duration};

pub fn delay(ms: u64) {
    thread::sleep(Duration::from_millis(ms));
}
