use std::io::{self, Write};

fn main() {
    println!("======== Arithmetic Calculator =======");
    println!("1. Addition");
    println!("2. Subtraction");
    println!("3. Multiplication");
    println!("4. Division");

    let choice = read_line("Choose an operation(1-4): ");
    let num1: f32 = read_line("Enter first number: ").trim().parse().expect("Please enter a valid number");

    let num2: f32 = read_line("Enter second number: ").trim().parse().expect("Please enter a valid number");

    match choice.trim() {
        "1" => println!("Result: {}", add(num1, num2)),
        "2" => println!("Result: {}", sub(num1, num2)),
        "3" => println!("Result: {}", multiplication(num1, num2)),
        "4" => {
            if num2 == 0.0 {
                println!("Cannot divide by zero");
            } else {
                println!("Result: {}", division(num1, num2));
            }
        }
        _ => println!("Invalid choice. Please select 1, 2, 3, 4"),
    }
}

fn read_line(prompt: &str) -> String {
    print!("{prompt}");
    io::stdout().flush().expect("Failed to flush stdout");

    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read input");
    input
}

fn add(num1: f32, num2: f32) -> f32 {
    num1 + num2
}

fn sub(num1: f32, num2: f32) -> f32 {
    num1 - num2
}

fn multiplication(num1: f32, num2: f32) -> f32 {
    num1 * num2
}

fn division(num1: f32, num2: f32) -> f32 {
    num1 / num2
}
