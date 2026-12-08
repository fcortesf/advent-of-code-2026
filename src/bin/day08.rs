use std::fs;

fn main() {
    let content = fs::read_to_string("inputs/day08.txt")
        .expect("Failed to read input file");
    println!("Part 1: {}", part1(&content));
}

fn part1(content: &str) -> String {
    let (seed, start_position, len) = parse_input(content);
    let complete_pass = generate_word(seed,start_position, len);

    extract_password(&complete_pass, start_position, len)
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