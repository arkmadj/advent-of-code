use std::{collections::HashMap, env, fs, process};

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <file>", args[0]);
        process::exit(1);
    }
    let path = &args[1];

    let contents = fs::read_to_string(path).unwrap_or_else(|err| {
        eprintln!("Error loading {}: {}", path, err);
        process::exit(1)
    });

    let waypoints = contents.trim();

    let color_map: HashMap<char, usize> =
        "roygbv".chars().enumerate().map(|(i, c)| (c, i)).collect();

    let step = |from: usize, to: usize| -> usize {
        let d = (to + 6 - from) % 6;
        if d == 0 { 6 } else { d }
    };

    let mut total_distance = 0;
    let mut current = color_map[&'r'];
    for c in waypoints.chars() {
        let next = color_map[&c];
        total_distance += step(current, next);
        current = next;
    }
    println!("Total distance: {}", total_distance);

    let mut counts = [0usize; 6];
    for c in waypoints.chars() {
        counts[color_map[&c]] += 1
    }

    let mut total_long_distance = 0;
    let mut current = color_map[&'r'];
    for _ in 0..waypoints.chars().count() {
        for distance in (1..=6).rev() {
            let target = (current + distance) % 6;
            if counts[target] > 0 {
                counts[target] -= 1;
                total_long_distance += distance;
                current = target;
                break;
            }
        }
    }
    println!("Total long distance: {}", total_long_distance);
}
