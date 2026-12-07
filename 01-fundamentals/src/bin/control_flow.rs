fn main() {
    let score = 85;

    // `if` / `else` as an expression
    let grade = if score >= 80 {"A"} else {"B"};
    println!("Grade: {grade}");

    let score = 78;
    let status = if score >= 80 {
        "Distinction"
    } else if score >= 50 {
        "Pass"
    } else {
        "Retry"
    };

    // `loop` returning a value on break
    let mut count = 0;
    let reached = loop {
        counter += 1;
        if counter == 3 {
            break counter * 10; // exits loop
        }
    };

    println!("Loop result: {reached}");

    let mut attempts = 0;
    let result = loop {
        attempts += 1;
        if attempts == 2 {
            continue; // skip printing on attempt 2
        }
        if attempts == 4 {
            break attempts * 10; // exit loop and return 40
        }
    };

    // `while` loop
    let mut countdown = 3;
    while countdown > 0 {
        println!("{countdown}...");
        countdown -= 1;
    }

    // `for` loop over a range (`1..=3` includes 3; `1..3` stops before 3)
    for n in 1..=3 {
        println!("Step {n}");
    }

    let languages = ["Rust", "Go", "C"];
    for lang in languages {
        println!("Language: {lang}");
    }
}