#[path = "day10/model.rs"]
mod model;

use model::{
    Board, Coordinates, Direction, Tile,
    movement, find_start_and_target,
    parse_input, split_region,
};

use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashSet},
    fs,
};

#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct Candidate {
    score: i32,
    steps: usize,
    position: Coordinates,
}

fn main() {
    let content = fs::read_to_string("inputs/day10.txt").expect("Failed to read input file");
    println!("Part 1: {}", part1(&content));
}

fn part1(content: &str) -> usize {
    let row_boards = parse_input(content);
    let mut elf_result = 1;

    for rboard in &row_boards {
        elf_result *= split_region(rboard)
            .iter()
            .map(find_shortest_single_board_path)
            .sum::<usize>();
    }

    elf_result
}

fn find_shortest_single_board_path(board: &Board) -> usize {
    let (start, target) = find_start_and_target(board);

    find_shortest_path(board, start, target)
}

fn score(current_position: Coordinates, target: Coordinates, steps: usize) -> i32 {
    let (x, y) = current_position;
    let (tx, ty) = target;

    (x - tx).abs() + (y - ty).abs() + steps as i32
}

fn find_shortest_path(board: &[Vec<Tile>], start: Coordinates, target: Coordinates) -> usize {
    let mut candidates: BinaryHeap<Reverse<Candidate>> = BinaryHeap::new();
    let mut explored_positions: HashSet<Coordinates> = HashSet::new();

    candidates.push(Reverse(Candidate {
        score: score(start, target, 0),
        steps: 0,
        position: start,
    }));

    while let Some(Reverse(candidate)) = candidates.pop() {
        if candidate.position == target {
            return candidate.steps;
        }

        if !explored_positions.insert(candidate.position) {
            continue;
        }

        for direction in Direction::ALL {
            if let Some(new_candidate_position) = movement(candidate.position, direction, &board)
                && !explored_positions.contains(&new_candidate_position)
            {
                candidates.push(Reverse(Candidate {
                    score: score(new_candidate_position, target, candidate.steps + 1),
                    steps: candidate.steps + 1,
                    position: new_candidate_position,
                }));
            }
        }
    }

    panic!("No solution")
}
