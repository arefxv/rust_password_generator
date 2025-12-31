use rand::Rng;
use text_io::read;

fn main() {
    println!("=== Password Generator ===\n");

    println!("Enter Password Length (8-32): ");
    let length: usize = read!();

    if length < 8 || length > 32 {
        println!("Please enter a password between 8 and 32");
        return;
    }
    
    println!("Include Symbols? (y/n)");
    let include_symbols: String = read!();

    println!("How many passwords to generate? ");
    let count: usize = read!();

    if count < 1 || count > 10 {
        println!("Please enter a number between 1 and 10");
        return;
    }

    for i in 1..=count {
        let password = generate_password(length, &include_symbols);
        println!("{}. {}", i , password);
    }
}

fn generate_password(length: usize, include_symbols: &str) -> String{

    let mut characters = String::from("abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789");
    let mut password = String::new();
    let mut rng = rand::rng();

    if include_symbols == "y" || include_symbols == "Y" {
        characters.push_str("!@#$%^&*()-_=+[]{}|;:,.<>?");
    }

    for _ in 0..length {
        let random_index = rng.random_range(0..characters.len());
        let random_char = characters.chars().nth(random_index).unwrap();
        password.push(random_char);
    }

    password
}






