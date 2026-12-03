

pub fn solve() {
    //let program = "vvvvvv";
    let program = include_str!("input.txt");
    let total_distance = run_program(program);
    println!("Total traveled distance: {total_distance}");
}

fn run_program(program: &str) -> usize {
    const PATTERN: &str = &"roygbv";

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
