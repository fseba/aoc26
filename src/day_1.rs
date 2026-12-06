use std::cmp::Reverse;

use std::collections::HashMap;
use std::fs;

const INPUT_PATH: &str = "input/test_input_day_1";

pub(crate) fn multiply_most_common(path: &str) -> u64 {
    let content = fs::read_to_string(path).expect("Failed to read file");
    let mut counts = HashMap::new();
    for line in content.lines() {
        counts.insert(line, counts.get(line).unwrap_or(&0) + 1);
    }

    let mut sorted = counts.into_iter().collect::<Vec<_>>();
    sorted.sort_by_key(|&(_, c)| Reverse(c));

    sorted
        .into_iter()
        .take(3)
        .map(|(a, _)| a.parse::<u64>().expect("Failed to parse number"))
        .product()
}

pub(crate) fn multiply_least_common(path: &str) -> u64 {
    let content = fs::read_to_string(path).expect("Failed to read file");
    let mut counts = HashMap::new();
    for line in content.lines() {
        counts.insert(line, counts.get(line).unwrap_or(&0) + 1);
    }

    let mut sorted = counts.into_iter().collect::<Vec<_>>();
    sorted.sort_by_key(|&(_, c)| c);

    sorted
        .into_iter()
        .take(3)
        .map(|(a, _)| a.parse::<u64>().expect("Failed to parse number"))
        .product()
}

#[test]
pub(crate) fn test_multiply_most_common() {
    let result = multiply_most_common(INPUT_PATH);
    assert_eq!(result, 186276); // Replace with the expected result based on your test input
}

#[test]
pub(crate) fn test_multiply_least_common() {
    let result = multiply_least_common(INPUT_PATH);
    assert_eq!(result, 193050); // Replace with the expected result based on your test input
}
