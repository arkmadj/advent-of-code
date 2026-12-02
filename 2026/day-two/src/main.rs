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

    let first = waypoints.chars().next().expect("waypoints is empty");
    let mut total_distance = if first == 'r' { 6 } else { color_map[&first] };
    for (a, b) in waypoints.chars().zip(waypoints.chars().skip(1)) {
        if color_map[&a] >= color_map[&b] {
            total_distance += 6 - (color_map[&a] - color_map[&b]);
        } else {
            total_distance += color_map[&b] - color_map[&a];
        }
    }
    println!("Total distance: {}", total_distance);
}
