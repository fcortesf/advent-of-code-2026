use std::{env, fs};

fn main() {
    let contents = fs::read_to_string("inputs/day04.txt").expect("Failed to read input file");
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

fn part1(content: &str) -> usize {
    content
        .lines()
        .map(eval_barcode)
        .sum()
}

fn part2(content: &str) -> usize {
    let barcode: String = content.lines().collect();

    eval_barcode(&barcode)
}

fn eval_barcode(barcode: &str) -> usize {
    for i in 1..=barcode.len() {
        let instructions = &barcode[..i];
        if instructions_meet_barcode(&instructions, &barcode) {
            return instructions.len();
        }
    }

    0
}

fn instructions_meet_barcode(instructions: &str, barcode: &str) -> bool {
    let mut instructions_chars: Vec<char> = instructions.chars().collect();

    for (i, barcode_char) in barcode.chars().enumerate()  {
        let instruction_index = i % instructions_chars.len();

        let generated_char = instructions_chars[instruction_index];

        if generated_char != barcode_char 
            && generated_char != '?' 
            && barcode_char != '?' 
        {
            return false;
        }

        if generated_char == '?' && barcode_char != '?' {
            instructions_chars[instruction_index] = barcode_char;
        }
    }

    true
}