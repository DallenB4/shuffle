use std::io::{self, Read, Write};

pub fn get_user_input_i64(prompt: &str, min: i64, max: i64) -> i64 {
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
                println!("Please enter a number between {} and {}.", min, max);
            }
            _ => println!("Error reading input."),
        }
    }
}

pub fn get_user_input_bool(prompt: &str) -> bool {
    let mut buffer = [0u8; 32];
    loop {
        io::stdout().flush().unwrap();
        print!("{} [y/n]", prompt);
        io::stdout().flush().unwrap();

        match io::stdin().read(&mut buffer) {
            Ok(n) if n > 0 => {
                let input_str = str::from_utf8(&buffer[..n]).unwrap_or("").trim();
                let first_char = input_str.chars().next().map(|c| c.to_ascii_lowercase());
                match first_char {
                    Some('y') => return true,
                    Some('n') => return false,
                    _ => println!("Please enter [y/n]."),
                };
            }
            _ => println!("Error reading input.")
        }
    }
}
