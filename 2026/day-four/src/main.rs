use std::{env, fs, process};

fn period_fits(barcode: &[u8], p: usize) -> bool {
    for r in 0..p {
        let mut seen: Option<u8> = None;
        for &c in barcode.iter().skip(r).step_by(p) {
            if c == b'?' {
                continue;
            }
            match seen {
                None => seen = Some(c),
                Some(prev) if prev != c => return false,
                Some(_) => {}
            }
        }
    }
    true
}

fn min_instructions(barcode: &str) -> usize {
    let bytes = barcode.as_bytes();
    let n = bytes.len();

    (1..=n).find(|&p| period_fits(bytes, p)).unwrap_or(n.max(1))
}

fn solve(input: &str) -> usize {
    input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(min_instructions)
        .sum()
}

fn main() {
    let path = env::args()
        .nth(1)
        .unwrap_or_else(|| "input.txt".to_string());
    let input = fs::read_to_string(&path).unwrap_or_else(|err| {
        eprintln!("Could not read {path}: {err}");
        process::exit(1);
    });
    println!("Part 1: {}", solve(&input));
}
