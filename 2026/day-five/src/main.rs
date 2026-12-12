use std::{
    collections::{HashSet, VecDeque},
    env, fs, usize,
};

const SCREEN_MAX: u128 = 9_999;

enum Button {
    Append(String),
    Mul(u128),
    Div(u128),
    Replace(char, char),
    Oct,
    Bksp,
}

fn parse(text: &str) -> Vec<Button> {
    text.split('[')
        .filter_map(|chunk| chunk.split(']').next())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| {
            if s == "oct" {
                Button::Oct
            } else if s == "bksp" {
                Button::Bksp
            } else if let Some(n) = s.strip_prefix('*') {
                Button::Mul(n.parse().unwrap())
            } else if let Some(n) = s.strip_prefix('/') {
                Button::Div(n.parse().unwrap())
            } else if let Some((a, b)) = s.split_once("->") {
                Button::Replace(a.chars().next().unwrap(), b.chars().next().unwrap())
            } else {
                Button::Append(s.to_string())
            }
        })
        .collect()
}

fn press(v: u128, b: &Button) -> Option<u128> {
    match b {
        Button::Append(a) => {
            if v == 0 {
                a.parse().ok()
            } else {
                format!("{v}{a}").parse().ok()
            }
        }
        Button::Mul(a) => v.checked_mul(*a),
        Button::Div(a) => v.checked_div(*a),
        Button::Replace(from, to) => v.to_string().replace(*from, &to.to_string()).parse().ok(),
        Button::Oct => format!("{v:o}").parse().ok(),
        Button::Bksp => Some(v / 10),
    }
}

fn part1(buttons: &[Button], presses: usize) -> u128 {
    let mut seen: HashSet<u128> = HashSet::from([0]);
    let mut frontier: HashSet<u128> = HashSet::from([0]);
    for _ in 0..presses {
        frontier = frontier
            .iter()
            .flat_map(|&v| buttons.iter().filter_map(move |b| press(v, b)))
            .collect();
        seen.extend(&frontier);
    }
    seen.iter().sum()
}

fn part2(buttons: &[Button]) -> u128 {
    let mut seen = vec![false; SCREEN_MAX as usize + 1];
    let mut queue = VecDeque::from([0u128]);
    seen[0] = true;
    while let Some(v) = queue.pop_front() {
        for b in buttons {
            match press(v, b) {
                Some(n) if n <= SCREEN_MAX && !seen[n as usize] => {
                    seen[n as usize] = true;
                    queue.push_back(n);
                }
                _ => {}
            }
        }
    }
    (0..=SCREEN_MAX).filter(|&n| seen[n as usize]).sum()
}

fn main() {
    let text = match env::args().nth(1) {
        Some(path) => fs::read_to_string(path).expect("could not read input file"),
        None => "[9] [*9] [/2] [1->9] [oct] [bksp]".to_string(),
    };
    let buttons = parse(&text);
    println!("Part 1: {}", part1(&buttons, 3));
    println!("Part 2: {}", part2(&buttons));
}
