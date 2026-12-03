use std::{env, fs};

fn main() {
    let contents = fs::read_to_string("inputs/day03.txt").expect("Failed to read input file");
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

fn part1(content: &str) -> i32 {
    let mut squares = 0;
    let map: Vec<Vec<char>> = generate_map(content);
    let height = map.len();
    let width = map[0].len();

    let max_square_size = height.min(width);

    for square_size in 1..max_square_size {
        for row in 0..(height - square_size) {
            for column in 0..(width - square_size) {
                if is_square(&map, row, column, square_size) {
                    squares+=1;
                }
            }
        }
    }

    squares
}

fn part2(content: &str) -> i32 {
    let mut squares = 0;
    let map: Vec<Vec<char>> = generate_map(content);
    let height = map.len();
    let width = map[0].len();

    let max_square_size = height.min(width);

    for square_size in 1..max_square_size {
        for row in 0..(height - square_size) {
            for column in 0..(width - square_size) {
                squares+=number_squares_including_rotated(&map, row, column, square_size);
            }
        }
    }

    squares
}

fn generate_map(content: &str) -> Vec<Vec<char>> {
    content
        .lines()
        .map(|line| line.chars().collect())
        .collect()
}

fn is_square(
    map: &[Vec<char>],
    row: usize,
    column: usize,
    square_size: usize,
) -> bool {
    is_square_with_rotation(map, row, column, square_size, 0)
}

fn is_square_with_rotation(
    map: &[Vec<char>],
    row: usize,
    column: usize,
    square_size: usize,
    rotation: usize
) -> bool {
    is_tree(map[row][column + rotation]) 
    && is_tree(map[row + rotation][column + square_size])
    && is_tree(map[row + square_size - rotation][column]) 
    && is_tree(map[row + square_size][column +square_size - rotation]) 
}

fn is_tree(symbol: char) -> bool {
    symbol == '#'
}

fn number_squares_including_rotated(
    map: &[Vec<char>],
    row: usize,
    column: usize,
    square_size: usize,
) -> i32 {
    let mut squares = 0;
    for rotation_level in 0..square_size {
        if is_square_with_rotation(map, row, column, square_size, rotation_level) {
            squares+=1;
        }
    }

    squares
}

