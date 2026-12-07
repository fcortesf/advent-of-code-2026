use std::{collections::{HashMap, HashSet}, fs, time::Instant};

type Coordinates = (i32, i32);
type Instructions = HashMap<String, Vec<Action>>;

#[derive(Clone)]
enum Action {
    At(Coordinates),
    From(Coordinates, String),
    Between(String, String),
}

impl Action {
    fn dependencies(&self) -> Vec<&str> {
        match self {
            Action::At(_) => vec![],
            Action::From(_, origin) => vec![origin.as_str()],
            Action::Between(a, b) => vec![a.as_str(), b.as_str()],
        }
    }

    fn resolve(&self, known_locations: &HashMap<String, Coordinates>) -> Option<Coordinates> {
        match self {
            Action::At(position) => Some(*position),

            Action::From(offset, origin) => {
                let position = known_locations.get(origin)?;
                Some(from_point(*offset, *position))
            }

            Action::Between(a, b) => {
                let point_a = known_locations.get(a)?;
                let point_b = known_locations.get(b)?;

                Some(between(*point_a, *point_b))
            }
        }
    }
}

fn main() {
    let contents = fs::read_to_string("inputs/day07.txt")
        .expect("Failed to read input file");

    let start = Instant::now();
    let result = part1(&contents);
    let elapsed = start.elapsed();

    println!("Part 1: {:?} - {:?}", result, elapsed);

    let start = Instant::now();
    let alternative_result = part1_alternative(&contents);
    let alternative_elapsed = start.elapsed();

    println!("Part 1 alternative: {:?} - {:?}", 
        alternative_result, alternative_elapsed);

    println!("Part 2: {:?}", part2(&contents));
}

fn part1(content: &str) -> Coordinates {
    let instructions = parse_instructions(content);

    let lava_map = build_complete_map(&instructions);

    *lava_map.get("SHOVEL").unwrap()
}

fn part1_alternative(content: &str) -> Coordinates {
    let instructions = parse_instructions(content);

    resolve_location("SHOVEL", &instructions).unwrap()
}

fn part2(content: &str) -> Coordinates {
    let initial_instructions = parse_instructions(content);
    let instructions = expand_instructions(&initial_instructions);

    let lava_map = build_complete_map(&instructions);

    *lava_map.get("X").unwrap()

    //resolve_location("X", &instructions).unwrap()
}

fn build_complete_map(instructions: &Instructions) -> HashMap<String, Coordinates> {
    let mut known_locations = HashMap::new();
    let mut previous_count: usize;

    loop {
        previous_count = known_locations.len();
        for (key, actions) in instructions {
            if !known_locations.contains_key(key)
                && let Some(solved) = actions.iter()
                    .find_map(|action| action.resolve(&known_locations))
            {
                known_locations.insert(key.clone(), solved);
            }
        }

        if known_locations.len() == previous_count {
            break;
        }
    }

    known_locations
}

fn resolve_location(target: &str, instructions: &Instructions) -> Option<Coordinates> {
    let mut known_locations = HashMap::new();
    let mut visiting = HashSet::new();

    resolve_location_recursive(target, instructions, &mut known_locations, &mut visiting)
}

fn resolve_location_recursive(
    target: &str,
    instructions: &Instructions,
    known_locations: &mut HashMap<String, Coordinates>,
    visiting: &mut HashSet<String>,
) -> Option<Coordinates> {
    if let Some(position) = known_locations.get(target) {
        return Some(*position);
    }

    let actions = instructions.get(target)?;

    if !visiting.insert(target.to_string()) {
        return None;
    }

    for action in actions {
        let dependencies_solved = action.dependencies()
            .into_iter()
            .all(|dependency| {
                resolve_location_recursive(
                    dependency,
                    instructions,
                    known_locations,
                    visiting,
                ).is_some()
            });

        if dependencies_solved
            && let Some(position) = action.resolve(known_locations)
        {
            known_locations.insert(target.to_string(), position);
            visiting.remove(target);

            return Some(position);
        }
    }

    visiting.remove(target);

    None
}

fn from_point(offset: Coordinates, origin: Coordinates) -> Coordinates {
    (origin.0 + offset.0, origin.1 + offset.1)
}

fn between(point_a: Coordinates, point_b: Coordinates) -> Coordinates {
    ((point_a.0 + point_b.0) / 2, (point_a.1 + point_b.1) / 2)
}

fn parse_instructions(content: &str) -> Instructions {
    let mut instructions: HashMap<String, Vec<Action>> = Instructions::new();

    for line in content.lines().filter(|line| !line.trim().is_empty()) {
        let (target, instruction) = line.split_once(" is ").unwrap();

        let action = if let Some(position) = instruction.strip_prefix("at ") {
            Action::At(parse_coordinates(position))

        } else if let Some(points) = instruction.strip_prefix("between ") {
            let (a, b) = points.split_once(" and ").unwrap();

            Action::Between(a.to_string(), b.to_string())

        } else {
            let (offset, origin) = instruction.split_once(" from ").unwrap();

            Action::From(parse_coordinates(offset), origin.to_string())
        };

        instructions
            .entry(target.to_string())
            .or_default()
            .push(action);
    }

    instructions
}

fn expand_instructions(instructions: &Instructions) -> Instructions {
    let mut expanded = instructions.clone();

    for (target, actions) in instructions {
        for action in actions {
            if let Action::From(offset, origin) = action {
                expanded
                    .entry(origin.clone())
                    .or_default()
                    .push(Action::From(
                        (-offset.0, -offset.1),
                        target.clone(),
                    ));
            }
        }
    }

    expanded
}

fn parse_coordinates(input: &str) -> Coordinates {
    let (x, y) = input.split_once(',').unwrap();

    (x.parse::<i32>().unwrap(), y.parse::<i32>().unwrap())
}
