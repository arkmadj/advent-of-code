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

fn grid_positions(adj: &[Vec<usize>]) -> Vec<(i64, i64)> {
    if adj.len() == 1 {
        return vec![(0, 0)];
    }
    let corners: Vec<usize> = (0..adj.len()).filter(|&i| adj[i].len() == 2).collect();
    assert_eq!(
        corners.len(),
        4,
        "expected 4 corners, found {}",
        corners.len()
    );

    let a = corners[0];
    let dist_a = bfs(adj, a);
    let side = corners[1..].iter().map(|&c| dist_a[c]).min().unwrap() as i64;
    let b = *corners[1..]
        .iter()
        .find(|&&c| dist_a[c] as i64 == side)
        .unwrap();
    let dist_b = bfs(adj, b);
    (0..adj.len())
        .map(|i| {
            let (da, db) = (dist_a[i] as i64, dist_b[i] as i64);
            ((da + db - side) / 2, (da - db + side) / 2)
        })
        .collect()
}

fn part2(input: &str, anchors: [(&str, (i64, i64)); 3], target: &str) -> (i64, i64) {
    let (names, adj) = parse(input);
    let pos = grid_positions(&adj);
    let lookup = |id: &str| -> (i64, i64) {
        let i = names
            .iter()
            .position(|n| n == id)
            .unwrap_or_else(|| panic!("light {id} not found"));
        pos[i]
    };

    let g: Vec<(i64, i64)> = anchors.iter().map(|(id, _)| lookup(id)).collect();
    let p: Vec<(i64, i64)> = anchors.iter().map(|&(_, xy)| xy).collect();

    let (g_a, g_b) = (
        (g[1].0 - g[0].0, g[1].1 - g[0].1),
        (g[2].0 - g[0].0, g[2].1 - g[0].1),
    );
    let (d_a, d_b) = (
        (p[1].0 - p[0].0, p[1].1 - p[0].1),
        (p[2].0 - p[0].0, p[2].1 - p[0].1),
    );

    let det = g_a.0 * g_b.1 - g_b.0 * g_a.1;
    assert!(
        det != 0,
        "lights {}, {}, {} are in a straight line",
        anchors[0].0,
        anchors[1].0,
        anchors[2].0
    );
    let inv = [[g_b.1, -g_b.0], [-g_a.1, g_a.0]];

    let m = [
        [
            d_a.0 * inv[0][0] + d_b.0 * inv[1][0],
            d_a.0 * inv[0][1] + d_b.0 * inv[1][1],
        ],
        [
            d_a.1 * inv[0][0] + d_b.1 * inv[1][0],
            d_a.1 * inv[0][1] + d_b.1 * inv[1][1],
        ],
    ];

    let t = lookup(target);
    let (dr, dc) = (t.0 - g[0].0, t.1 - g[0].1);
    let x_num = m[0][0] * dr + m[0][1] * dc;
    let y_num = m[1][0] * dr + m[1][1] * dc;
    assert!(
        x_num % det == 0 && y_num % det == 0,
        "anchors don't fit a rotated/flipped grid"
    );

    (p[0].0 + x_num / det, p[0].1 + y_num / det)
}

fn main() {
    let path = env::args()
        .nth(1)
        .unwrap_or_else(|| "input.txt".to_string());
    let input = fs::read_to_string(&path).unwrap_or_else(|e| panic!("can't read {path}: {e}"));
    println!("Part 1: {}", part1(&input));
    let anchors = [("1", (47, 30)), ("2", (29, 59)), ("3", (56, 35))];
    let (x, y) = part2(&input, anchors, "2026");
    println!("Part 2: {x},{y}");
}
