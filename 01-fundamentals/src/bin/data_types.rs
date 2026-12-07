fn main(){
    // Scalars && Compounds
    // Scalars (integers, floats, booleans, character): single values.
    // Compounds (tuples, fixed-size arrays): multiple values.

    // integers: {signed: (i8, i16, i32, i64, i128, isize), unsigned: (u8, u16, u16, u32, u64, u128, usize)}
    // float: f32, f64
    // Booleans: bool: true, flase
    // Characters: written in single quotes
    let count:i32 = -10;
    let ports: u16 = 8080;
    let price = 19.99;      // defaults to f64
    let is_ready = true;    // bool
    let badge = '🦀';       // 4-byte Unicode char

    println!("{count}, {ports}, {price}, {is_ready}, {badge}");

    // Tuples: (mixed types, fixed length)
    let user: (&str, i32, bool) = ("Developer", 10, true);
    let (name, level, active)   = user;     // destructuring.
    println!("Name: {name}, Level: {level}, Active: {active}");
    println!("First item via dot index: {}", user.0);

    // Arrays: (same type, fixed lenght)
    let score: [i32; 4] = [80, 90, 85, 95];  // [type; length]
    let zeros: [0; 3];                       // shorthand for [0, 0, 0]
    println!("First score: {}, Third zero: {}", scores[0], zeros[2]);
}