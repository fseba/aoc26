use std::fs;

pub fn travel(path: &str) -> usize {
    let content = fs::read_to_string(path).unwrap_or(path.to_string());
    let waypoints = "roygbv";
    let n = waypoints.len();
    let mut sum: usize = 0;
    let mut current_position = 0;

    let arranged_content: String = "rvbgyo"
        .chars()
        .flat_map(|c| std::iter::repeat_n(c, content.matches(c).count()))
        .collect();

    for char in arranged_content.chars() {
        if let Some(next_position) = waypoints.find(char) {
            sum += (next_position + n - current_position - 1) % n + 1;
            current_position = next_position;
            // INFO: previous solution
            // if current_position == next_position {
            //     sum += waypoints.len();
            // } else if current_position < next_position {
            //     sum += next_position - current_position;
            //     current_position = next_position;
            // } else if current_position > next_position {
            //     sum += waypoints.len() - (current_position - next_position);
            //     current_position = next_position;
            // }
        };
    }
    sum
}

#[test]
fn rybryb_travels_32() {
    let input = "rybryb";
    let result = 32;
    let distance = travel(input);
    assert_eq!(distance, result);
}

#[test]
fn groovyyoyo_travels_55() {
    let input = "groovyyoyo";
    let result = 55;
    let distance = travel(input);
    assert_eq!(distance, result);
}

#[test]
fn vrvbvg_travels_33() {
    let input = "vrvbvg";
    let result = 33;
    let distance = travel(input);
    assert_eq!(distance, result);
}

#[test]
fn roygbvroygbvroygbv_travels_103() {
    let input = "roygbvroygbvroygbv";
    let result = 103;
    let distance = travel(input);
    assert_eq!(distance, result);
}
