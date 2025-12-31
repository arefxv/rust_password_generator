# Password Generator 🔐

A simple and secure command-line password generator written in Rust.

## Features

✅ Generate passwords with customizable length (8-32 characters)  
✅ Optional special symbols for extra security  
✅ Generate multiple passwords at once (up to 10)  
✅ Random and cryptographically secure  

## Installation

Make sure you have Rust installed. Then:
```bash
git clone https://github.com/arefxv/rust-password-generator
cd rust-password-generator
cargo build --release
```

## Usage

Run the program:
```bash
cargo run
```

You'll be prompted to:
1. Enter desired password length (8-32)
2. Choose whether to include symbols (y/n)
3. Specify how many passwords to generate (1-10)

### Example
```
=== Password Generator ===

Enter Password Length (8-32): 
16
Include Symbols? (y/n): 
y
How many passwords to generate? (1-10): 
3

=== Generated Passwords ===
1. k#9@mL$p!2xRqVt
2. 8^zM@4aB3kL%9mP
3. *2xQzr&St!7uV@9
```

## Technologies Used

- **Rust** - Systems programming language
- **rand** - Random number generation
- **text_io** - User input handling

## Author

**Aref** - Blockchain Security Specialist at Secudity
