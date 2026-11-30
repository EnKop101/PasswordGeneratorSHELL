
use rand::{Rng, RngExt};
use std::io;

const UPPERCASE: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
const LOWERCASE: &str = "abcdefghijklmnopqrstuvwxyz";
const NUMBERS: &str = "0123456789";
const SYMBOLS: &str = "!@#$%^&*()-_=+[]{}?";

fn main() {
    let mut length: usize = 32;
    let mut include_upper: bool = false;
    let mut include_lower: bool = false;
    let mut include_symbols: bool = false;
    let mut include_numbers: bool = true;

    if length < 4 {
        println!("Minimum length: 4")
    }

    if !include_upper && !include_lower && !include_numbers {
        // Always have either upper or lower true. Never both false.
        println!("WARNING! Both UPPER and LOWER cannot be false if NUMBERS are also false!");
        include_lower = true;
    }

    generate_password(length, include_upper, include_lower, include_symbols, include_numbers);
}

fn generate_password(
    length: usize,
    include_upper: bool,
    include_lower: bool,
    include_symbols: bool,
    include_numbers: bool
)  -> Result<String, &'static str> {
    let mut charset: Vec<char> = Vec::new();

    if include_upper { charset.extend(UPPERCASE.chars()); }
    if include_lower { charset.extend(LOWERCASE.chars()); }
    if include_symbols { charset.extend(SYMBOLS.chars()); }
    if include_numbers { charset.extend(NUMBERS.chars()); }

    if include_upper && include_lower {
        // If upper and lower is both included double numbers and symbols to ensure even chances.
        if include_symbols { charset.extend(SYMBOLS.chars()); }
        if include_numbers { charset.extend(NUMBERS.chars()); }
    }

    let mut rng = rand::rng();
    let mut password: String = String::new();

    for _ in 0..length {
        let index = rng.random_range(0..charset.len());
        password.push(charset[index]);
    }

    print!("Generated Password: {}", &password);
    Ok(password)
}
