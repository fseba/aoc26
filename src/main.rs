mod day_1;

fn main() {
    day_1();
}

fn day_1() {
    let result = day_1::multiply_most_common("./input/input_day_1");
    println!("Resulst most common: {}", result);

    let result = day_1::multiply_least_common("./input/input_day_1");
    println!("Resulst least common: {}", result);
}
