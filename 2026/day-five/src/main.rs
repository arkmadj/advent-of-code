use std::{collections::HashSet, env, fs};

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

fn press(v: u128, b: &Button) -> u128 {
    match b {
        Button::Append(a) => {
            if v == 0 {
                a.parse().unwrap()
            } else {
                format!("{v}{a}").parse().unwrap()
            }
        }
        Button::Mul(a) => v * a,
        Button::Div(a) => v / a,
        Button::Replace(from, to) => v
            .to_string()
            .replace(*from, &to.to_string())
            .parse()
            .unwrap(),
        Button::Oct => format!("{v:o}").parse().unwrap(),
        Button::Bksp => v / 10,
    }
}

fn solve(buttons: &[Button], presses: usize) -> u128 {
    let mut seen: HashSet<u128> = HashSet::from([0]);
    let mut frontier: HashSet<u128> = HashSet::from([0]);
    for _ in 0..presses {
        frontier = frontier
            .iter()
            .flat_map(|&v| buttons.iter().map(move |b| press(v, b)))
            .collect();
        seen.extend(&frontier);
    }
    seen.iter().sum()
}

fn main() {
    let text = match env::args().nth(1) {
        Some(path) => fs::read_to_string(path).expect("could not read input file"),
        None => "[9] [*9] [/2] [1->9] [oct] [bksp]".to_string(),
    };
    let buttons = parse(&text);
    println!("{}", solve(&buttons, 3))
}
