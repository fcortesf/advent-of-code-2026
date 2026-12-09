#[path = "day09/model.rs"]
mod model;

use std::fs;

use model::{Coordinates, Pipe};

#[derive(Clone)]
struct Decision {
    board: Vec<Vec<Pipe>>,
    point: Coordinates,
    remaining_candidates: Vec<Pipe>,
}

fn main() {
    let content = fs::read_to_string("inputs/day09.txt").expect("Failed to read input file");
    println!("Part 2: {}", part2(&content));
}

fn part2(content: &str) -> usize {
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

    let total_pipes = board
    .iter()
    .flatten()
    .filter(|pipe| **pipe != Pipe::Obstruction)
    .count();

    let solution = find_one_loop_board(board, total_pipes)
        .expect("No solution found");

    get_print_cost(&solution)
}

fn find_one_loop_board(mut board: Vec<Vec<Pipe>>, total_pipes: usize) -> Option<Vec<Vec<Pipe>>> {
    let mut decisions: Vec<Decision> = Vec::new();

    loop {
        if !propagate_constraints(&mut board, total_pipes) {
            if !backtrack_until_valid_decission(&mut board, &mut decisions) {
                return None;
            }

            continue;
        }

        let Some(point) = find_next_damaged_pipe(&board) else {
            return Some(board);
        };

        let mut candidates = get_build_pipe_candidates(&board, point, total_pipes);

        let candidate = candidates.pop().unwrap();

        decisions.push(Decision {
            board: board.clone(),
            point,
            remaining_candidates: candidates,
        });

        let (x, y) = point;
        board[y as usize][x as usize] = candidate;
    }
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

fn get_build_pipe_candidates(
    board: &[Vec<Pipe>],
    point: Coordinates,
    total_pipes: usize,
) -> Vec<Pipe> {
    Pipe::PIPE_OPTIONS
        .into_iter()
        .filter(|pipe| pipe.fit_without_closing_loop(board, point, total_pipes))
        .collect()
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

fn backtrack_until_valid_decission(
    board: &mut Vec<Vec<Pipe>>,
    decisions: &mut Vec<Decision>,
) -> bool {
    while let Some(mut decision) = decisions.pop() {
        if let Some(candidate) = decision.remaining_candidates.pop() {
            *board = decision.board.clone();

            let (x, y) = decision.point;
            board[y as usize][x as usize] = candidate;

            decisions.push(decision);

            return true;
        }
    }

    false
}

fn find_next_damaged_pipe(board: &[Vec<Pipe>]) -> Option<Coordinates> {
    for (y, row) in board.iter().enumerate() {
        for (x, pipe) in row.iter().enumerate() {
            if *pipe == Pipe::DamagedTrace {
                return Some((x as i32, y as i32));
            }
        }
    }

    None
}

fn propagate_constraints(board: &mut [Vec<Pipe>], total_pipes: usize) -> bool {
    loop {
        let mut board_changed = false;

        for row in 0..board.len() {
            for column in 0..board[row].len() {
                if board[row][column] != Pipe::DamagedTrace {
                    continue;
                }

                let point = (column as i32, row as i32);
                let mut candidates = get_build_pipe_candidates(board, point, total_pipes);

                match candidates.len() {
                    0 => return false,
                    1 => {
                        board[row][column] = candidates.pop().unwrap();
                        board_changed = true;
                    }
                    _ => {}
                }
            }
        }

        if !board_changed {
            return true;
        }
    }
}
