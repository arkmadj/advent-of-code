use std::{
    collections::{HashMap, VecDeque},
    env, fs, usize,
};

fn parse(input: &str) -> (Vec<String>, Vec<Vec<usize>>) {
    let mut index: HashMap<&str, usize> = HashMap::new();
    let mut names: Vec<String> = Vec::new();
    let mut adj: Vec<Vec<usize>> = Vec::new();

    fn id_of<'a>(
        s: &'a str,
        index: &mut HashMap<&'a str, usize>,
        names: &mut Vec<String>,
        adj: &mut Vec<Vec<usize>>,
    ) -> usize {
        let s = s.trim();
        *index.entry(s).or_insert_with(|| {
            names.push(s.to_string());
            adj.push(Vec::new());
            names.len() - 1
        })
    }

    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let (left, right) = line
            .split_once('-')
            .unwrap_or_else(|| panic!("bad line: {line}"));
        let a = id_of(left, &mut index, &mut names, &mut adj);
        for b_str in right.split(',').filter(|s| !s.trim().is_empty()) {
            let b = id_of(b_str, &mut index, &mut names, &mut adj);
            adj[a].push(b);
            adj[b].push(a);
        }
    }
    for list in adj.iter_mut() {
        list.sort_unstable();
        list.dedup();
    }
    (names, adj)
}

fn bfs(adj: &[Vec<usize>], start: usize) -> Vec<usize> {
    let mut dist = vec![usize::MAX; adj.len()];
    let mut queue = VecDeque::new();
    dist[start] = 0;
    queue.push_back(start);
    while let Some(u) = queue.pop_front() {
        for &v in &adj[u] {
            if dist[v] == usize::MAX {
                dist[v] = dist[u] + 1;
                queue.push_back(v);
            }
        }
    }
    dist
}

fn part1(input: &str) -> String {
    let (names, adj) = parse(input);
    if names.len() == 1 {
        return names[0].clone();
    }
    let corners: Vec<usize> = (0..adj.len()).filter(|&i| adj[i].len() == 2).collect();
    assert_eq!(
        corners.len(),
        4,
        "expected 4 corners, found {}",
        corners.len()
    );
    let dists: Vec<Vec<usize>> = corners.iter().map(|&c| bfs(&adj, c)).collect();
    let middle = (0..adj.len())
        .find(|&i| dists.iter().all(|d| d[i] == dists[0][i]))
        .expect("no exact middle (is the grid side odd?)");
    names[middle].clone()
}

fn main() {
    let path = env::args()
        .nth(1)
        .unwrap_or_else(|| "input.txt".to_string());
    let input = fs::read_to_string(&path).unwrap_or_else(|e| panic!("can't read {path}: {e}"));
    println!("Part 1: {}", part1(&input));
}
