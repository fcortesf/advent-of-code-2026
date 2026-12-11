use std::fs;

type Interval = (i64, i64);
enum Condition {
    BiggerThan(i64),
    LowerThan(i64),
    True,
}

impl Condition {
    fn meet_condition(&self, acc: i64) -> bool {
        match self {
            Condition::BiggerThan(limit) => acc > *limit,
            Condition::LowerThan(limit) => acc < *limit,
            Condition::True => true,
        }
    }

    fn is_split_condition(&self) -> bool {
        !matches!(self, Condition::True)
    }

    fn matching_interval(&self, interval: Interval) -> Option<Interval> {
        let (min, max) = interval;

        let (new_min, new_max) = match self {
            Condition::BiggerThan(limit) => (min.max(limit + 1), max),
            Condition::LowerThan(limit) => (min, max.min(limit - 1)),
            Condition::True => interval,
        };

        if new_min > new_max {
            return None;
        }

        Some((new_min, new_max))
    }

    fn non_matching_interval(&self, interval: Interval) -> Option<Interval> {
        let (min, max) = interval;

        let (new_min, new_max) = match self {
            Condition::BiggerThan(limit) => (min, max.min(*limit)),
            Condition::LowerThan(limit) => (min.max(*limit), max),
            Condition::True => return None,
        };

        if new_min > new_max {
            return None;
        }

        Some((new_min, new_max))
    }
}

enum Instruction {
    AddFrom(i64),
    SubtractFrom(i64),
}

impl Instruction {
    fn execute(&self, acc: i64) -> i64 {
        match self {
            Instruction::AddFrom(value) => acc + value,
            Instruction::SubtractFrom(value) => value - acc,
        }
    }

    fn execute_reverse(&self, result: i64) -> i64 {
        match self {
            Instruction::AddFrom(value) => result - value,
            Instruction::SubtractFrom(value) => value - result,
        }
    }

    fn execute_reverse_interval(&self, result_interval: Interval) -> Interval {
        let (min, max) = result_interval;

        let a = self.execute_reverse(min);
        let b = self.execute_reverse(max);

        (a.min(b), a.max(b))
    }
}

type ConditionalInstruction = (Instruction, Condition);

pub trait ExecuteInstruction {
    fn execute(&self, acc: i64) -> i64;
    fn reverse_execution(&self, interval: Interval) -> Vec<Interval>;
}

impl ExecuteInstruction for ConditionalInstruction {
    fn execute(&self, acc: i64) -> i64 {
        let (instruction, condition) = self;
        if condition.meet_condition(acc) {
            return instruction.execute(acc);
        }

        acc
    }

    fn reverse_execution(&self, interval: Interval) -> Vec<Interval> {
        let (instruction, condition) = self;

        let reversed_interval = instruction.execute_reverse_interval(interval);

        if !condition.is_split_condition() {
            return vec![reversed_interval];
        }

        let mut candidates: Vec<Interval> = Vec::new();

        // Branch where the instruction was not executed
        if let Some(valid_interval) = condition.non_matching_interval(interval) {
            candidates.push(valid_interval);
        }

        // Branch where the instruction was executed
        if let Some(valid_interval) = condition.matching_interval(reversed_interval) {
            candidates.push(valid_interval);
        }

        candidates
    }
}

fn main() {
    let content = fs::read_to_string("inputs/day11.txt").expect("Failed to read input file");
    println!("Part 1: {}", part1(&content));
    let candidates = part2(&content);

    let total: i64 = candidates.iter().map(|(min, max)| max - min + 1).sum();

    println!("Part 2: {total}");
}

fn part1(content: &str) -> i64 {
    parse_input(content)
        .iter()
        .fold(2026, |acc, instruction| instruction.execute(acc))
}

fn part2(content: &str) -> Vec<Interval> {
    let reversed_instructions = parse_input(content).into_iter().rev();
    let mut candidates: Vec<Interval> = vec![(2026, 2026)];

    for instruction in reversed_instructions {
        let mut new_candidates: Vec<Interval> = Vec::new();

        for candidate_interval in candidates {
            let generated_candidates = instruction.reverse_execution(candidate_interval);

            new_candidates.extend(generated_candidates);
        }

        candidates = merge_intervals(new_candidates);
    }

    candidates
}

fn parse_input(content: &str) -> Vec<ConditionalInstruction> {
    content.lines().map(parse_instruction).collect()
}

fn parse_instruction(line: &str) -> ConditionalInstruction {
    let (operation, condition) = match line.split_once(" if ") {
        Some((operation, condition)) => (operation, parse_condition(condition)),
        None => (line, Condition::True),
    };

    let operation = operation.strip_prefix("acc = ").unwrap();

    let instruction = if let Some(value) = operation.strip_prefix("acc + ") {
        Instruction::AddFrom(value.parse().unwrap())
    } else if let Some(value) = operation.strip_suffix(" - acc") {
        Instruction::SubtractFrom(value.parse().unwrap())
    } else {
        panic!("Unknown instruction: {operation}");
    };

    (instruction, condition)
}

fn parse_condition(condition: &str) -> Condition {
    if let Some(value) = condition.strip_prefix("acc > ") {
        Condition::BiggerThan(value.parse().unwrap())
    } else if let Some(value) = condition.strip_prefix("acc < ") {
        Condition::LowerThan(value.parse().unwrap())
    } else {
        panic!("Unknown condition: {condition}");
    }
}

fn print_candidates(candidates: &[i64]) {
    let mut sorted = candidates.to_vec();
    sorted.sort_unstable();

    let output = sorted
        .iter()
        .map(|value| value.to_string())
        .collect::<Vec<_>>()
        .join(", ");

    println!("{output}");
}

fn merge_intervals(mut intervals: Vec<Interval>) -> Vec<Interval> {
    intervals.sort_unstable_by_key(|(min, _)| *min);

    let mut merged: Vec<Interval> = Vec::new();

    for (min, max) in intervals {
        if let Some(last) = merged.last_mut() {
            if min <= last.1.saturating_add(1) {
                last.1 = last.1.max(max);
                continue;
            }
        }

        merged.push((min, max));
    }

    merged
}
