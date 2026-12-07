// functions are declared using `fn` and use snake_case convention
// parameters must have explicit type annotation(name: Type)
// Return values/Types are indicated using `->`
// returned expression has no semicolon on last line



fn main(){
    // statements perform an action and do not return a value (usually ending with ;).
    // Expressions evaluate to a value without a trailing semicolon on the final line.

    greet("Developer");

    let doubled = double(6);
    println!("Doubled: {doubled}");

    // Block expression
    let result = {
        let base = 10;
        base + 5
    };
    println!("Block result: {result}");

    let add_result = print_sum(10, 20);
    println!("Result: {add_result:?}");
}

fn greet(name: &str) {
    println!("Hello, {name}!");
}

fn double(n: i32) -> i32{
    n * 2 // expression returned automatically coz of no semicolon
}

fn print_sum(a: i32, b: i32) {
    println!("Sum: {}", a + b);
}