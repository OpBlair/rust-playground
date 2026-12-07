// Brings `std::io` (as `io`) and the `Write` trait into scope so we can use `.flush()`
use std::io::{self, Write};

fn main() {
    // --- Output ---
    // `print!` writes text without a newline; `println!` appends a newline (`\n`) at the end.

    // --- Standard Input ---
    // `print!` leaves the cursor on the same line, so we flush stdout so the prompt shows right away.
    print!("Enter your name: ");
    io::stdout().flush().expect("Failed to flush stdout"); // `.expect(...)` crashes with a message if flushing fails

    // Creates an empty, growable `String` on the heap; `mut` allows `read_line` to fill it.
    let mut name = String::new();

    // Reads one line from stdin and passes a mutable reference (`&mut name`) so `read_line` can write into it.
    io::stdin().read_line(&mut name).expect("Failed to read line");

    // Shadows `name` with a trimmed version (removes leading/trailing spaces and the trailing `\n` / `\r\n`).
    let name = name.trim();
    println!("Hello, {name}");

    // Added a colon + space to match the style of the first prompt.
    print!("Enter your age: ");
    io::stdout().flush().expect("Failed to flush stdout");

    // Separate mutable `String` to hold raw text typed by the user (e.g., `"24\n"`).
    let mut age_input = String::new();
    io::stdin().read_line(&mut age_input).expect("Failed to read age");

    // `.trim()` strips `\n`, then `.parse::<u32>()` tries to turn the text into an unsigned 32-bit integer.
    // `match` handles both possible outcomes of `.parse()`: a valid number (`Ok`) or bad input (`Err`).
    match age_input.trim().parse::<u32>() {
        Ok(age) => println!("Next year you will be {}.", age + 1), // `age` is a `u32`, so adding `1` works
        Err(_) => println!("That wasn't a valid whole number."),   // `_` ignores the specific error details
    }
}