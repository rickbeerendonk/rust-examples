// European Union Public License version 1.2
// Copyright © 2026 Rick Beerendonk

fn main() {
    // Demonstrate floating point precision issues
    let sum = 0.1_f64 + 0.2;
    println!("sum equals 0.3: {}", sum == 0.3);

    // Epsilon is a very small value used to compare floating point numbers for approximate equality
    let epsilon = f64::EPSILON;
    println!("sum approximately equals 0.3: {}", (sum - 0.3).abs() < epsilon);
}
