use std::{collections::HashMap, cmp::Ordering, fs, env};
fn main() {
    let contents = fs::read_to_string("inputs/day01.txt")
        .expect("Failed to read input file");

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

fn locate_top_product(input_content: &str, comparator: impl Fn(&(&String, &i32), &(&String, &i32)) -> Ordering) -> i64 {
    let mut count_map: HashMap<String, i32> = HashMap::new();

    let elf_inventory_id = input_content
        .lines()
        .collect::<Vec<_>>();

    for id in elf_inventory_id {
        *count_map.entry(id.to_string()).or_insert(0) += 1;
    }

    let mut entries: Vec<_> = count_map.iter().collect();

    entries.sort_by(comparator);

    let top3 = entries.iter().take(3);

    let most_repeated_id = top3
        .map(|(id, _)| id.parse::<i64>().unwrap())
        .collect::<Vec<_>>();


    return most_repeated_id.iter().product();
}

fn part1(input_content: &str) -> i64 {
    return locate_top_product(input_content, |a, b| b.1.cmp(a.1));
}

fn part2(input_content: &str) -> i64 {
    return locate_top_product(input_content, |a, b| a.1.cmp(b.1));
}
