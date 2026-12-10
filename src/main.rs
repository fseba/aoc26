#![allow(dead_code)]
mod day_1;
mod day_2;

fn main() {
    day_2();
}

fn day_1() {
    let result = day_1::multiply_most_common("./input/input_day_1");
    println!("Result most common: {}", result);

    let result = day_1::multiply_least_common("./input/input_day_1");
    println!("Result least common: {}", result);
}

fn day_2() {
    let result = day_2::travel("./input/input_day_2");
    println!("Result: {}", result);
}
