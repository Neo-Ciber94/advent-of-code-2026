use std::collections::HashMap;

pub fn solve() {
    let input = include_str!("input.txt");
    let mut id_to_count = HashMap::<i32, u32>::new();

    for line in input.lines() {
        let id = line.parse::<i32>().expect("No a number");
        let count = id_to_count.entry(id).or_default();
        *count += 1;
    }

    let mut sorted_by_count = id_to_count.into_iter().collect::<Vec<(i32, u32)>>();
    sorted_by_count.sort_by(|a, b| a.1.cmp(&b.1).then(a.0.cmp(&b.0)));

    let total = sorted_by_count
        .iter()
        .take(3)
        .map(|(id, _)| *id)
        .reduce(|total, next| total * next);

    println!("Result: {total:?}");
}
