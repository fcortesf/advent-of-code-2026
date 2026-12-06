use std::{collections::{HashMap, HashSet}, fs};

fn main() {
    let contents = fs::read_to_string("inputs/day06.txt").expect("Failed to read input file");
    println!("Part 1: {}", part1(&contents));
    println!("Part 2: {}", part2(&contents));
}

fn part1(content: &str) -> usize {
    let lights_links = generate_links(content);
    let mut perimeter: HashSet<usize> = 
        lights_links.iter()
        .filter(|(_ , neighbours)| neighbours.len() < 4)
        .map(|(id,_)|*id)
        .collect();

    let mut last_perimeter: HashSet<usize> = HashSet::new();

    let mut already_visited: HashSet<usize> = perimeter.clone();

    while !perimeter.is_empty() {
        last_perimeter = perimeter;
        perimeter = generate_inner_perimeter(&last_perimeter, &already_visited, &lights_links);
        already_visited.extend(perimeter.iter());
    }

    *last_perimeter.iter().next().unwrap()
}

fn part2(content: &str) -> String  {
    let lights_links = generate_links(content);
    // Unnecessary geometry due to a poor initial design decision
    let d1 = get_distance_to_2026(&lights_links, 1);
    let d2 = get_distance_to_2026(&lights_links, 2);
    let d3 = get_distance_to_2026(&lights_links, 3);

    let sw_corner = get_sw_corner(&lights_links);

    let candidates1 = generate_candidates(47, 30, d1);
    let candidates2 = generate_candidates(29, 59, d2);
    let candidates3 = generate_candidates(56, 35, d3);

    // Should have built the damn grid in Part 1
    let corner_d1 = get_distance_to(&lights_links, sw_corner, 1) as i32;
    let corner_d2026 = get_distance_to(&lights_links, sw_corner, 2026) as i32;

    let coordinate_sum = 47 + 30 + corner_d2026 - corner_d1;

    let candidates: HashSet<_> = candidates1
        .intersection(&candidates2)
        .copied()
        .collect();

    let mut result: HashSet<_> = candidates
        .intersection(&candidates3)
        .copied()
        .collect();

    result.retain(|(x, y)| x + y == coordinate_sum);

    result.iter()
        .map(|(x, y)| format!("{x},{y}"))
        .collect::<Vec<_>>()
        .join(" | ")
}

fn generate_links(content: &str) -> HashMap<usize, HashSet<usize>> {
    let mut lights_links: HashMap<usize, HashSet<usize>> =  HashMap::new();

    for line in content.lines() {
        let (base, neigh) = line.split_once('-').unwrap();
        let base_number = base.parse::<usize>().unwrap();
        let neighbor_numbers = neigh.split(',')
            .map(|v| v.parse::<usize>().unwrap());

        for neighbor in neighbor_numbers {
            lights_links.entry(base_number).or_default().insert(neighbor);
            lights_links.entry(neighbor).or_default().insert(base_number);
        }

    }

    lights_links
}

fn generate_inner_perimeter(
    perimeter: &HashSet<usize>, 
    already_visited:  &HashSet<usize>, 
    lights_links: &HashMap<usize, HashSet<usize>>,
) -> HashSet<usize>{
    let mut inner_perimeter: HashSet<usize> = HashSet::new(); 

    for permitere_value in perimeter {
        let neighbors = lights_links.get(&permitere_value).unwrap();
        
        inner_perimeter.extend(neighbors.iter().filter(|n| !already_visited.contains(n)));
    }

    inner_perimeter
}

fn get_distance_to(lights_links: &HashMap<usize, HashSet<usize>>, start_number: usize, dest_number: usize) -> usize {
    let mut perimeter = HashSet::from([start_number]);

    let mut distance = 0;

    let mut already_visited = perimeter.clone();

    while !perimeter.contains(&dest_number) {
        distance+=1;
        perimeter = generate_inner_perimeter(&perimeter, &already_visited, &lights_links);
        already_visited.extend(perimeter.iter());
    }

    distance
}

fn get_distance_to_2026(lights_links: &HashMap<usize, HashSet<usize>>, start_number: usize) -> usize {
    get_distance_to(lights_links, start_number, 2026)
}

fn generate_candidates(
    x: i32,
    y: i32,
    distance: usize,
) -> HashSet<(i32, i32)> {
    let mut candidates = HashSet::new();
    let distance = distance as i32;

    for dx in -distance..=distance {
        let dy = distance - dx.abs();

        candidates.insert((x + dx, y + dy));
        candidates.insert((x + dx, y - dy));
    }

    candidates
}

fn get_sw_corner(lights_links: &HashMap<usize, HashSet<usize>>) -> usize {
    let corners = lights_links.iter()
        .filter(|(_, neighbors)| neighbors.len() == 2)
        .map(|(id, _)| *id);

    for corner in corners {
        let d1 = get_distance_to(lights_links, corner, 1) as i32;
        let d3 = get_distance_to(lights_links, corner, 3) as i32;
        // Based on how 1 and 3 are in the map (coordinates given in the exercise). SW -> 14
        if d3 - d1 == 14 {
            return corner;
        }
    }

    panic!("Southwest corner not found");
}