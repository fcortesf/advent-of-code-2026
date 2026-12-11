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
    total_distance: i32,
    min_distance: i32,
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

    candidates.push(Reverse(build_candidate(
        start_positions.clone(),
        target_positions,
        0,
    )));

    while let Some(Reverse(candidate)) = candidates.pop() {
        if candidate.positions == *target_positions {
            return candidate.steps;
        }

        if !explored_positions.insert(candidate.positions.clone()) {
            continue;
        }

        for direction in Direction::ALL {
            let new_positions: Vec<Coordinates> = candidate
                .positions
                .iter()
                .enumerate()
                .map(|(i, &position)| {
                    movement(position, direction, &boards[i])
                        .unwrap_or(position)
                })
                .collect();

            if !explored_positions.contains(&new_positions) {
                candidates.push(Reverse(build_candidate(
                    new_positions,
                    target_positions,
                    candidate.steps + 1,
                )));
            }
        }
    }

    panic!("No solution")
}

fn build_candidate(
    positions: Vec<Coordinates>,
    targets: &[Coordinates],
    steps: usize,
) -> Candidate {
    let mut max_distance = 0;
    let mut total_distance = 0;
    let mut min_distance = i32::MAX;

    for (position, target) in positions.iter().zip(targets.iter()) {
        let distance = position.distance(*target);

        max_distance = max_distance.max(distance);
        total_distance += distance;
        min_distance = min_distance.min(distance);
    }

    Candidate {
        score: max_distance + steps as i32,
        total_distance,
        min_distance,
        steps,
        positions,
    }
}