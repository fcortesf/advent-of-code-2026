use std::{cmp::Reverse, collections::HashMap, fs, env};
const COMPLETE_STEP: i32 = 6;

fn main() {
    println!("Hello World");

    let contents = fs::read_to_string("inputs/day02.txt")
        .expect("Failed to read input file");
    let arg = env::args().nth(1);

    match arg.as_deref() {
        Some("part1") => {
            println!("Part 1: {}", part1(&contents));
        }
        Some("part2") => {
            println!("Part 2: {}", part2(&contents));
        }
        None => {
            println!("Part 1: {}", part1(&contents));
            println!("Part 2: {}", part2(&contents));
        }
        Some(other) => {
            eprintln!("Unknown argument: {other}");
        }
    }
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

fn get_distance(current_position: i32, objective_position: i32) -> i32  {
    // Next time: (objective - current - 1).rem_euclid(COMPLETE_STEP) + 1. Learn: rem_euclid vs %
    let mut next_position = objective_position;
    if current_position >= objective_position {
        next_position += COMPLETE_STEP;
    }
    next_position - current_position
}

fn part1(content: &str) -> i32 {
    let mut current_position = 0;
    let mut travelled_distance = 0;

    let robot_objectives = content
        .chars()
        .map(color_to_value);

    for next_objective in robot_objectives {
        travelled_distance += get_distance(current_position, next_objective);
        current_position = next_objective;
    }

    travelled_distance
}

fn part2(content: &str) -> i32 {
    let mut count_map: HashMap<char, i32> = HashMap::new();

    let mut current_position = 0;
    let mut travelled_distance = 0;

    let robot_objectives = content
        .chars();

    for objective in robot_objectives {
        *count_map.entry(objective).or_insert(0) += 1;
    }

    let mut colors: Vec<char> = count_map.keys().copied().collect();

    colors.sort_by_key(|color| Reverse(get_distance(current_position, color_to_value(*color))));

    for color_key in colors {
        let next_objective = color_to_value(color_key);
        travelled_distance += get_distance(current_position, next_objective);
        travelled_distance += (count_map.get(&color_key).unwrap() - 1) * COMPLETE_STEP;
        current_position = next_objective;
    }

    travelled_distance
}
