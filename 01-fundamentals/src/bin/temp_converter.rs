use std::io::{self, Write};

fn main() {
    println!("===== TEMPERATURE CONVERTER =====");

    let mut temp = String::new();
    let mut choice_from = String::new();
    let mut choice_to = String::new();

    print!("Enter temperature: ");
    io::stdout().flush().expect("Failed to flush");

    io::stdin().read_line(&mut temp).expect("Invalid number");

    let temp: f32 = temp.trim().parse().expect("Invalid number");

    println!("Convert from: ");
    println!("1. Celsius");
    println!("2. Fahrenheit");
    println!("3. Kelvin");

    print!("Your choice: ");
    io::stdout().flush().expect("Failed to flush");

    io::stdin().read_line(&mut choice_from).expect("Invalid number");

    let choice_from: i32 = choice_from.trim().parse().expect("Invalid number");

    println!("Convert to: ");
    println!("1. Celsius");
    println!("2. Fahrenheit");
    println!("3. Kelvin");

    print!("Your choice: ");
    io::stdout().flush().expect("Failed to flush");

    io::stdin().read_line(&mut choice_to).expect("Invalid number");

    let choice_to: i32 = choice_to.trim().parse().expect("Invalid number");

    if choice_from == 1 && choice_to == 2 {
        let cel_fah = (temp * 9.0/5.0) + 32.0;
        println!("{temp} C = {cel_fah} F");

    } else if choice_from == 1 && choice_to == 3 {
        let cel_kel = temp + 273.15;
        println!("{temp} C = {cel_kel} K");

    } else if choice_from == 2 && choice_to == 1 {
        let fah_cel = (temp - 32.0) * 5.0/9.0;
        println!("{temp} F = {fah_cel} C");

    } else if choice_from == 2 && choice_to == 3 {
        
        let fah_kel = (temp - 32.0) * 5.0/9.0 + 273.15;
        println!("{temp} F = {fah_kel} K");
    } else if choice_from == 3 && choice_to == 1 {
        let kel_cel = temp - 273.15;
        println!("{temp} K = {kel_cel} C");

    } else if choice_from == 3 && choice_to == 2 {
        let kel_fah = (temp - 273.15)* 9.0/5.0 + 32.0;
        println!("{temp} K = {kel_fah} F");
    }
}
