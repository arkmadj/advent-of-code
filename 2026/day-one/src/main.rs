use std::{collections::HashMap, env, fs, process};

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <file>", args[0]);
        process::exit(1);
    }
    let path = &args[1];

    let contents = fs::read_to_string(path).unwrap_or_else(|err| {
        eprintln!("Error reading {}: {}", path, err);
        process::exit(1);
    });

    let ids: Vec<i64> = contents
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| {
            line.parse().unwrap_or_else(|_| {
                eprintln!("Not a number: {:?}", line);
                process::exit(1);
            })
        })
        .collect();

    let counts = freq_map(&ids);
    let mut sorted: Vec<_> = counts.into_iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let top3_product: Option<i64> = sorted
        .iter()
        .take(3)
        .try_fold(1i64, |acc, (key, _)| acc.checked_mul(*key));
    println!("Top 3 by frequency: {:?}", &sorted[..sorted.len().min(3)]);
    match top3_product {
        Some(p) => println!("Product of top 3 ids: {}", p),
        None => eprintln!("Overflow: product is too large for i64"),
    }
    let bottom3_product: Option<i64> = sorted
        .iter()
        .rev()
        .take(3)
        .try_fold(1i64, |acc, (key, _)| acc.checked_mul(*key));
    match bottom3_product {
        Some(p) => println!("Product of bottom 3 ids: {}", p),
        None => eprintln!("Overflow: product is too large for i64"),
    }
}

fn freq_map<T: std::hash::Hash + Eq + Clone>(items: &[T]) -> HashMap<T, usize> {
    let mut map = HashMap::new();
    for item in items {
        *map.entry(item.clone()).or_insert(0) += 1
    }
    map
}
