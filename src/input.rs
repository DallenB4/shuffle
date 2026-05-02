use crate::{messages::Message};
use std::{fmt::Display, io::{self, Read, Write}, str};

pub fn get_user_input_i64(prompt: impl Display, min: i64, max: i64) -> i64 {
    let mut buffer = [0u8; 32];
    loop {
        io::stdout().flush().unwrap();
        print!("{}", prompt);
        io::stdout().flush().unwrap();

        match io::stdin().read(&mut buffer) {
            Ok(n) if n > 0 => {
                let input_str = str::from_utf8(&buffer[..n]).unwrap_or("").trim();
                if let Ok(num) = input_str.parse::<i64>()
                    && num >= min
                    && num <= max
                {
                    return num;
                }
                println!("{}", Message::InputRangeError { min, max });
            }
            _ => println!("{}", Message::InputReadError),
        }
    }
}

pub fn get_user_input_bool(prompt: impl Display, default: Option<bool>) -> bool {
    let suffix = match default {
        None => "[y/n]",
        Some(true) => "[Y/n]",
        Some(false) => "[y/N]",
    };

    let mut buffer = [0u8; 32];
    loop {
        io::stdout().flush().unwrap();
        print!("{} {} ", prompt, suffix);
        io::stdout().flush().unwrap();

        match io::stdin().read(&mut buffer) {
            Ok(n) if n > 0 => {
                let input = str::from_utf8(&buffer[..n]).unwrap_or("").trim();
                if input.is_empty() {
                    if let Some(d) = default {
                        return d;
                    }
                } else {
                    match input.chars().next().unwrap().to_ascii_lowercase() {
                        'y' => return true,
                        'n' => return false,
                        _ => {}
                    }
                }
            }
            Ok(_) => {
                if let Some(d) = default {
                    return d;
                }
            }
            Err(_) => {}
        }
        println!("{}", Message::InputBoolError);
    }
}

pub fn wait_for_input() {
    let mut buffer = [0u8; 1];
    io::stdout().flush().unwrap();
    print!("\n{}", Message::InputAnyPrompt);
    io::stdout().flush().unwrap();

    let _ = io::stdin().read(&mut buffer);
}
