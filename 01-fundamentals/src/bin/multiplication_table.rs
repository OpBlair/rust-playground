fn main() {
    println!("===== MULTIPLICATION TABLE =====");
    for m in 1..=5 {
        for n in 1..=5 {
            print!("{n} x {m} = {:>2} | ", m * n);
        }
        println!();
    }
}
