use std::collections::HashMap;


pub fn solve_day_1() {
    let input = include_str!("input.txt");
    let mut  id_to_count = HashMap::<i32, u32>::new();

    for line in input.lines() {
        let id = line.parse::<i32>().expect("No a number");
        
    }

    println!("Total lines: {}", count);
}