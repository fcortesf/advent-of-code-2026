use std::fs;

fn main() {
    let contents = fs::read_to_string("inputs/day03.txt").expect("Failed to read input file");
    println!("Part 1: {}", part1(&contents));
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
    is_tree(map[row][column]) 
    && is_tree(map[row][column + square_size])
    && is_tree(map[row + square_size][column]) 
    && is_tree(map[row + square_size][column +square_size]) 
}

fn is_tree(symbol: char) -> bool {
    symbol == '#'
}