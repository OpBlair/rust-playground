fn main() {
    // Arithmetic operators
    let a = 17;
    let b = 5;
    println!("add: {}, sub: {}, mul: {}, div: {}, rem: {}", a + b, a - b, a * b, a / b, a % b);

    // Comparison operators
    let equal = a == b;
    let not_equal = a != b;
    let greater = a > b;
    let at_least = a >= 17;
    println!("eq: {equal}, ne: {not_equal}, gt: {greater}, ge: {at_least}");

    // Logical operators (short-circuiting on `bool`)
    let has_key = true;
    let is_locked = false;
    let can_enter = has_key && !is_locked;
    let needs_help = !has_key || is_locked;
    println!("can_enter: {can_enter}, needs_help: {needs_help}");

    // Bitwise Operators (on `u8` so bit patterns are easy to read)
    let x: u8 = 0b1100; // 12
    let y: u8 = 0b1010; // 10
    println!(
        "and: {:04b}, or: {:04b}, xor: {:04b}, not_x: {:08b}, shl: {:04b}, shr: {:04b}",
        x & y,
        x | y,
        x ^ y,
        !x,
        x << 1,
        y >> 1
    );

    // Compound Assignment (mutates in place; returns `()`)
    let mut score = 10;
    score += 5;  // 15
    score *= 2;  // 30
    score -= 6;  // 24
    score /= 4;  // 6
    score %= 4;  // 2
    println!("score after compound assignments: {score}");

    // Expressions & Statements
    let stmt_result = {
        let temp = score + 8; // statement ending with `;`
        temp * 10             // expression (no `;`) -> block evaluates to `100`
    };
    println!("expression block value: {stmt_result}");
}