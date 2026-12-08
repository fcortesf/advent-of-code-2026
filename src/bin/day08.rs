use std::fs;

fn main() {
    let content = fs::read_to_string("inputs/day08.txt")
        .expect("Failed to read input file");
    println!("Part 1: {}", part1(&content));
    println!("Part 2: {}", part2(&content));
}

fn part1(content: &str) -> String {
    let (seed, start_position, len) = parse_input(content);
    let complete_pass = generate_word(seed,start_position, len);

    extract_password(&complete_pass, start_position, len)
}

fn part2(content: &str) -> String {
    let (seed, mut start_position, len) = parse_input(content);

    start_position += 100000000000000;

    let mut password = String::new();

    for pass_letter_position in start_position..start_position+len {
        password.push(get_letter_by_position(seed, pass_letter_position));
    } 

    password    
}

fn generate_word(seed: &str, start_position: usize, len: usize) -> String {
    let mut password = seed.to_owned();
    let mut step = 1;
    while password.len() < start_position + len {
        password = generate_word_step(&password, step);
        step += 1;
    }

    password
}

fn extract_password(password: &str, start_position: usize, len: usize) -> String {
    password[start_position - 1 .. start_position + len - 1]
        .chars()
        .collect()
}

fn generate_word_step(base_word: &str, step: usize) -> String {
    let next_key: String = base_word[step-1..(step*2-1)]
        .chars()
        .rev()
        .collect();

    format!("{base_word}{next_key}")
}

fn parse_input(content: &str) -> (&str, usize, usize) {
    let mut lines = content.lines();

    let seed = lines.next().unwrap()
        .strip_prefix("Seed: ").unwrap();

    let start_position = lines.next().unwrap()
        .strip_prefix("Password start: ").unwrap()
        .parse::<usize>().unwrap();

    let len = lines.next().unwrap()
        .strip_prefix("Password length: ").unwrap()
        .parse::<usize>().unwrap();

    (seed, start_position, len)
}

// Easy to find
fn len_by_step(seed_len: usize, step: usize) -> usize {
    seed_len + step*(step+1)/2
}

// Solving previous formula for step gives:
fn step_by_len(seed_len: usize, len: usize) -> usize {
    if len <= seed_len {
        return 0;
    }

    let delta = (len - seed_len) as f64;

    (((1.0 + 8.0 * delta).sqrt() - 1.0) / 2.0).ceil() as usize
}

// Position, not index
fn source_position(seed_len: usize, position: usize) -> usize {
    let current_step = step_by_len(seed_len, position);
    if current_step == 0 {
        return position;
    }

    let step_len = len_by_step(seed_len, current_step);

    (current_step) + (step_len - position)
}

fn get_letter_by_position(seed: &str, position: usize) -> char {
    let mut current_position = position;

    while current_position > seed.len() {
        current_position = source_position(seed.len(), current_position);
    }

    seed.as_bytes()[current_position - 1] as char
}
