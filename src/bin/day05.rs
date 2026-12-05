use std::{collections::HashSet, env, fs};

enum Button {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace(u64, u64),
    Octal,
    Backspace,
}

fn main() {
    let contents = fs::read_to_string("inputs/day05.txt").expect("Failed to read input file");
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

fn part1(content: &str) -> u64 {
    let buttons: Vec<Button> = content
        .split_whitespace()
        .map(parse_button)
        .collect();

    let mut generated_numbers: HashSet<u64> = HashSet::from([0]);
    let mut current_tree_level: HashSet<u64> = HashSet::from([0]);

    for _ in 0..3 {
        current_tree_level = explore_tree_level_without_limit(&buttons, &mut generated_numbers, &current_tree_level);
    }

    generated_numbers.iter().sum()
}

fn part2(content: &str) -> u64 {
    let buttons: Vec<Button> = content
        .split_whitespace()
        .map(parse_button)
        .collect();

    let mut generated_numbers: HashSet<u64> = HashSet::from([0]);
    let mut current_tree_level: HashSet<u64> = HashSet::from([0]);

    while !current_tree_level.is_empty(){
        current_tree_level = explore_tree_level(&buttons, &mut generated_numbers, &current_tree_level, 9999);
    }

    generated_numbers.iter().sum()
}

fn explore_tree_level(
    buttons: &Vec<Button>, 
    generated_numbers: &mut HashSet<u64>, 
    current_tree_level: &HashSet<u64>,
    limit: u64,
) -> HashSet<u64> {
    let mut next_tree_level: HashSet<u64> = HashSet::new();

    for value in current_tree_level {
        let generated_values = explore_number(*value, generated_numbers, buttons, limit);
        next_tree_level.extend(&generated_values);
        generated_numbers.extend(&generated_values);
    }
    next_tree_level
}

fn explore_tree_level_without_limit(
    buttons: &Vec<Button>, 
    generated_numbers: &mut HashSet<u64>, 
    current_tree_level: &HashSet<u64>,
) -> HashSet<u64> {
    explore_tree_level(buttons, generated_numbers, current_tree_level, u64::MAX)
}

fn explore_number(
    value: u64, 
    generated_numbers: &HashSet<u64>, 
    buttons: &Vec<Button>,
    limit: u64,
) -> HashSet<u64> {
    let mut explored_numbers: HashSet<u64> = HashSet::new();

    for button in buttons {
        let value = apply_button(value, button);

        if !generated_numbers.contains(&value) && value <= limit {
            explored_numbers.insert(value);
        }
    }

    explored_numbers
}

fn apply_button(value: u64, button: &Button) -> u64 {
    match button {
        Button::Append(n) => value * 10 + n, // Warning => it only works for 0-9
        Button::Multiply(n) => value * n,
        Button::Divide(n) => value / n,
        Button::Replace(from, to) => replace(value, *from, *to),
        Button::Octal => octal(value),
        Button::Backspace => value / 10,
    }
}

fn octal(value: u64) -> u64 {
    format!("{:o}", value).parse().unwrap()
}

fn replace(value: u64, from: u64, to:u64) -> u64 {
    value.to_string()
        .replace(&from.to_string(), &to.to_string())
        .parse()
        .unwrap()
}


fn parse_button(input: &str) -> Button {
    let value = input.trim_matches(['[', ']']);

    match value {
        "oct" => Button::Octal,
        "bksp" => Button::Backspace,

        _ => {
            if let Some(number) = value.strip_prefix('*') {
                Button::Multiply(number.parse().unwrap())
            } else if let Some(number) = value.strip_prefix('/') {
                Button::Divide(number.parse().unwrap())
            } else if let Some((from, to)) = value.split_once("->") {
                Button::Replace(
                    from.parse().unwrap(),
                    to.parse().unwrap(),
                )
            } else {
                Button::Append(value.parse().unwrap())
            }
        }
    }
}