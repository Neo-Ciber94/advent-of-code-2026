use std::collections::HashMap;

pub fn solve_day_1() {
    let input = include_str!("input.txt");
    let mut id_to_count = HashMap::<i32, u32>::new();

    for line in input.lines() {
        let id = line.parse::<i32>().expect("No a number");
        let count = id_to_count.entry(id).or_default();
        *count += 1;
    }

    let mut sorted_by_count = id_to_count.into_iter().collect::<Vec<(i32, u32)>>();
    sorted_by_count.sort_by(|a, b| b.1.cmp(&a.1).then(b.0.cmp(&a.0)));

    let total = sorted_by_count
        .iter()
        .take(3)
        .map(|(id, _)| *id)
        .reduce(|total, next| total * next);

    println!("Result: {total:?}");
}
