
use rand::{Rng, RngExt};
use std::io;

const UPPERCASE: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
const LOWERCASE: &str = "abcdefghijklmnopqrstuvwxyz";
const NUMBERS: &str = "0123456789";
const SYMBOLS: &str = "!@#$%^&*()-_=+[]{}?";

fn main() {
    println!("Hello, world");
    let mut lenght: usize = 32;
    let mut include_upper: bool = true;
    let mut include_lower: bool = true;
    let mut include_symbols: bool = true;
    let mut include_numbers: bool = true;


    if !include_upper && !include_lower && !include_numbers {
        // Always have either upper or lower true. Never both false.
        println!("WARNING! Both UPPER and LOWER cannot be false if NUMBERS are also false!");
        include_lower = true;
    } 

    generate_password(lenght, include_upper, include_lower, include_symbols, include_numbers);
}

fn generate_password(
    length: usize,
    include_upper: bool,
    include_lower: bool,
    include_symbols: bool,
    include_numbers: bool
){
    let mut charset: Vec<char> = Vec::new();

    if include_upper { charset.extend(UPPERCASE.chars()); }
    if include_lower { charset.extend(LOWERCASE.chars()); }
    if include_symbols { charset.extend(SYMBOLS.chars()); }
    if include_numbers { charset.extend(NUMBERS.chars()); }

    let mut rng = rand::rng();
    let mut password: String = String::new();

    for _ in 0..length {
        let index = rng.random_range(0..charset.len());
        let character = charset[index];

        password.push(character);
    }
}