use std::fs;
const COMPLETE_STEP: i32 = 6;

fn main() {
    println!("Hello World");

    let contents = fs::read_to_string("inputs/day02.txt")
        .expect("Failed to read input file");
    println!("Part 1: {}", part1(&contents));
}

fn color_to_value(color: char) -> i32 {
    match color {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Unknown color: {color}"),
    }
}

fn part1(content: &str) -> i32 {
    let mut current_position = 0;
    let mut next_position;
    let mut travelled_distance = 0;

    let robot_objetives = content
        .chars()
        .map(|c| color_to_value(c))
        .collect::<Vec<_>>();

    for next_objetive in robot_objetives {
        next_position = next_objetive;
        if current_position >= next_objetive {
            next_position += COMPLETE_STEP;
        }
        travelled_distance += next_position - current_position;
        current_position = next_objetive;
    }

    travelled_distance
}