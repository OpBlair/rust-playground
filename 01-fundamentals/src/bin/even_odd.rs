use std::io::{self, Write};

fn main() {
    let mut number = String::new();

    print!("Enter a number: ");
    io::stdout().flush().expect("Failed to flush");

    io::stdin().read_line(&mut number).expect("Failed to read input");

    let number: i32 = match number.trim().parse(){
        Ok(value) => value,
        Err(_) => {
            println!("Please enter a valid whole number!");
            return;
        }
    };

    if number % 2 == 0 {
        println!("The number {number} you entered is even");
    } else {
        println!("The number {number} you entered is odd");
    }
}
