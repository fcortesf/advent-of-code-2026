#[path = "day09/model.rs"]
mod model;

use std::fs;

use model::{Coordinates, Pipe};

fn main() {
    let content = fs::read_to_string("inputs/day09.txt").expect("Failed to read input file");
    println!("Part 1: {}", part1(&content));
}

fn part1(content: &str) -> usize {
    let mut board = parse_input(content);

    loop {
        let mut board_changed = false;

        for row in 0..board.len() {
            for column in 0..board[row].len() {
                let point: Coordinates = (column as i32, row as i32);
                if let Some(build_pipe) = build_pipe(&board, point) {
                    board_changed = true;
                    board[row][column] = build_pipe;
                }
            }
        }

        if !board_changed {
            break;
        }
    }

    get_print_cost(&board)
}

fn parse_input(content: &str) -> Vec<Vec<Pipe>> {
    content
        .lines()
        .map(|line| {
            line.chars()
                .map(|c| match c {
                    '#' => Pipe::Obstruction,
                    '.' => Pipe::DamagedTrace,
                    '|' => Pipe::VerticalTrace,
                    '-' => Pipe::HorizontalTrace,
                    'F' => Pipe::CornerF,
                    '7' => Pipe::Corner7,
                    'L' => Pipe::CornerL,
                    'J' => Pipe::CornerJ,
                    _ => panic!("Unknown pipe: {c}"),
                })
                .collect()
        })
        .collect()
}

fn build_pipe(board: &[Vec<Pipe>], point: Coordinates) -> Option<Pipe> {
    let (x, y) = point;

    if board[y as usize][x as usize] != Pipe::DamagedTrace {
        return None;
    }

    let mut candidate = None;

    for pipe in Pipe::PIPE_OPTIONS {
        if pipe.fit(board, point) {
            if candidate.is_some() {
                return Option::None;
            }
            candidate = Some(pipe);
        }
    }

    candidate
}

fn get_print_cost(board: &[Vec<Pipe>]) -> usize {
    let mut total_cost = 0;

    for (y, row) in board.iter().enumerate() {
        for (x, pipe) in row.iter().enumerate() {
            let position_factor = 1 + y + 1000 * x;
            total_cost += pipe.print_cost() * position_factor;
        }
    }

    total_cost
}

