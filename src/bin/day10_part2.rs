#[path = "day10/model.rs"]
mod model;

use model::{
    Board, Coordinates, Direction, find_start_and_target, movement, parse_input, split_region,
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
    positions: Vec<Coordinates>,
}

pub trait Distance {
    fn distance(&self, target: Coordinates) -> i32;
}

impl Distance for Coordinates {
    fn distance(&self, target: Coordinates) -> i32 {
        (self.0 - target.0).abs() + (self.1 - target.1).abs()
    }
}

fn main() {
    let content = fs::read_to_string("inputs/day10.txt").expect("Failed to read input file");
    println!("Part 1: {}", part2(&content));
}

fn part2(content: &str) -> usize {
    parse_input(content)
        .iter()
        .map(find_shortest_single_region)
        .product()
}

fn find_shortest_single_region(board: &Board) -> usize {
    let region_boards = split_region(board);

    let (starts, targets) = region_boards.iter().map(find_start_and_target).unzip();

    find_shortest_path(&region_boards, &starts, &targets)
}

fn score(current_positions: &Vec<Coordinates>, targets: &Vec<Coordinates>, steps: usize) -> i32 {
    let max_distance = current_positions
        .iter()
        .zip(targets.iter())
        .map(|(position, target)| position.distance(*target))
        .max()
        .unwrap_or(0);

    max_distance + steps as i32
}

fn find_shortest_path(
    boards: &Vec<Board>,
    start_positions: &Vec<Coordinates>,
    target_positions: &Vec<Coordinates>,
) -> usize {
    let mut candidates: BinaryHeap<Reverse<Candidate>> = BinaryHeap::new();
    let mut explored_positions: HashSet<Vec<Coordinates>> = HashSet::new();

    candidates.push(Reverse(Candidate {
        score: score(start_positions, target_positions, 0),
        steps: 0,
        positions: start_positions.clone(),
    }));

    while let Some(Reverse(candidate)) = candidates.pop() {
        if candidate.positions == *target_positions {
            return candidate.steps;
        }

        if !explored_positions.insert(candidate.positions.clone()) {
            continue;
        }

        if explored_positions.len() % 100_000 == 0 {
            println!(
                "Explored: {} | Pending: {} | Steps: {} | Score: {}",
                explored_positions.len(),
                candidates.len(),
                candidate.steps,
                candidate.score
            );
        }

        for direction in Direction::ALL {
            let new_positions: Vec<Coordinates> = candidate
                .positions
                .iter()
                .enumerate()
                .map(|(i, &position)| movement(position, direction, &boards[i]).unwrap_or(position))
                .collect();

            if !explored_positions.contains(&new_positions) {
                candidates.push(Reverse(Candidate {
                    score: score(&new_positions, target_positions, candidate.steps + 1),
                    steps: candidate.steps + 1,
                    positions: new_positions,
                }));
            }
        }
    }

    panic!("No solution")
}
