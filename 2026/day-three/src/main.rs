use std::{env, fs, process};

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <file>", args[0]);
        process::exit(1);
    }
    let path = &args[1];

    let contents = fs::read_to_string(path).unwrap_or_else(|err| {
        eprintln!("Error loading {} : {}", path, err);
        process::exit(1);
    });

    let grid: Vec<Vec<char>> = contents
        .lines()
        .map(|lines| lines.chars().collect())
        .collect();

    let is_tree = |r: usize, c: usize| grid.get(r).and_then(|row| row.get(c)) == Some(&'#');

    let mut total_squares = 0;
    for i in 0..grid.len() {
        for j in 0..grid[i].len() {
            if !is_tree(i, j) {
                continue;
            }
            let mut size = 1;
            while i + size < grid.len() {
                if is_tree(i, j + size) && is_tree(i + size, j) && is_tree(i + size, j + size) {
                    total_squares += 1;
                }
                size += 1;
            }
        }
    }
    println!("Total squares: {}", total_squares);

    let trees: Vec<(i64, i64)> = grid
        .iter()
        .enumerate()
        .flat_map(|(r, row)| {
            row.iter()
                .enumerate()
                .filter(|&(_, &ch)| ch == '#')
                .map(move |(c, _)| (r as i64, c as i64))
        })
        .collect();

    let at = |r: i64, c: i64| r >= 0 && c >= 0 && is_tree(r as usize, c as usize);

    let mut total_valid_squares = 0;
    for &(r1, c1) in &trees {
        for &(r2, c2) in &trees {
            let (dr, dc) = (r2 - r1, c2 - c1);
            if dr >= 0 && dc > 0 && at(r1 + dc, c1 - dr) && at(r2 + dc, c2 - dr) {
                total_valid_squares += 1;
            }
        }
    }
    println!("Total valid squares: {}", total_valid_squares);
}
