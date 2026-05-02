use crate::messages::Message;
use crate::time::{delay, Pacing};

pub fn print_header(msg: Message) {
    println!("\n{}", msg);
    delay(Pacing::PhaseShift);
}

pub fn print_section(msg: Message) {
    println!("\n{}", msg);
    delay(Pacing::Standard);
}

pub fn print_action(msg: Message) {
    println!("{}", msg);
    delay(Pacing::Standard);
}

pub fn print_fast(msg: Message) {
    println!("{}", msg);
    delay(Pacing::Fast);
}

pub fn print_result(msg: Message) {
    println!("{}", msg);
    delay(Pacing::Dramatic);
}

pub fn clear_lines(lines: usize) {
    print!("\x1b[{}A\x1b[J", lines);
}
