use std::fs;

enum Condition {
    BiggerThan(i64),
    LowerThan(i64),
    True
}

impl Condition {
    fn meet_condition(&self, acc: i64) -> bool {
         match self {
            Condition::BiggerThan(limit) => acc > *limit,
            Condition::LowerThan(limit) => acc < *limit,
            Condition::True => true,
        }
    }
}

enum Instruction {
    AddFrom(i64),
    SubtractFrom(i64)
}

impl Instruction {
    fn execute(&self, acc: i64) -> i64 {
        match self {
            Instruction::AddFrom(value) => acc + value,
            Instruction::SubtractFrom(value) => value - acc,
        }
    }
}

type ConditionalInstruction = (Instruction, Condition);

pub trait ExecuteInstruction {
    fn execute(&self, acc: i64) -> i64;
}

impl ExecuteInstruction for ConditionalInstruction {
    fn execute(&self, acc: i64) -> i64 {
        let (instruction, condition) = self;
        if condition.meet_condition(acc) {
            return instruction.execute(acc);
        }

        acc
    }
}

fn main() {
    let content = fs::read_to_string("inputs/day11.txt").expect("Failed to read input file");
    println!("Part 1: {}", part1(&content));
}

fn part1(content: &str) -> i64 {
    parse_input(content)
        .iter()
        .fold(2026, |acc, instruction| instruction.execute(acc))
}

fn parse_input(content: &str) -> Vec<ConditionalInstruction> {
    content.lines().map(parse_instruction).collect()
}

fn parse_instruction(line: &str) -> ConditionalInstruction {
    let (operation, condition) = match line.split_once(" if ") {
        Some((operation, condition)) => {
            (operation, parse_condition(condition))
        }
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