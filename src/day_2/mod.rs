use std::{collections::HashMap, iter::repeat};

const PATTERN: &str = &"roygbv";

pub fn solve() {
    let is_part_2 = true;

    //let program = "vvvvvv";
    let input = include_str!("input.txt");
    //let input = "vrvbvg";

    let program = if is_part_2 {
        rearrange_program(input)
    } else {
        input.to_owned()
    };

    let total_distance = run_program(&program);
    println!("Total traveled distance: {total_distance}");
}

fn rearrange_program(program: &str) -> String {
    let mut chars = program.trim().chars().collect::<Vec<char>>();
    chars.sort_by_key(|c| match c {
        'r' => 5,
        'v' => 4,
        'b' => 3,
        'g' => 2,
        'y' => 1,
        'o' => 0,
        _ => unreachable!(),
    });

    chars.iter().rev().collect()
}

fn run_program(program: &str) -> usize {
    let mut waypoints_pattern = PATTERN.chars().cycle().skip(1);
    let mut total_distance = 0;

    for next_instruction in program.chars() {
        let is_valid_instruction = PATTERN.contains(next_instruction);

        if !is_valid_instruction {
            continue;
        }

        while let Some(c) = waypoints_pattern.next() {
            total_distance += 1;

            if c == next_instruction {
                break;
            }
        }
    }

    total_distance
}

#[cfg(test)]
mod tests {
    #[test]
    fn sample_1() {
        assert_eq!(&super::rearrange_program("vrvbvg"), "rvvvbg");
    }
}
