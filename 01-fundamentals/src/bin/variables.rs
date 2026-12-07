fn main() {
    let age = 10;
    let name = "Developer";

    println!("Name: {}", name);
    println!("Age: {}", age);

    // --- immutable variables ---
    let x = 10; // immutable by default
    // x = 20; // error: cannot assign twice to immutable variable `x`

    // --- mutable variables ---
    let mut y = "hello, pal"; // `mut` allows changing the value, not the data type
    y = "good morning sir"; // works: same type (&str)
    // y = 10; // error: expected `&str`, found integer

    // --- shadowing variables ---
    let x = x + 5; // shadows previous `x` (now 15) and can even change type
    println!("Shadowed x: {}", x);

    // --- constants ---
    // constants cannot be `mut` or shadowed, and require an explicit type annotation
    const MAX_ATTEMPTS: u32 = 3;
    println!("Max attempts: {}", MAX_ATTEMPTS);


    // --- variable scope ---
    // RULE: Inside vs Outside: inner block can see outer block, outer blocks cannot see inner blocks
    let outer = 100;
    {
        let inner = 50;
        println!("Inner sees outer ({outer}) and inner ({inner})");
    }
    // println!("{}", inner); // error: `inner` is out of scope here
    println!("Outer still has: {outer}");
}