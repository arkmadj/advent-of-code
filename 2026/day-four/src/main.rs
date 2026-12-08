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

const MOD: u64 = 998_244_353;
const ROOT: u64 = 3;

fn pow_mod(mut base: u64, mut exp: u64) -> u64 {
    let mut result = 1;
    base %= MOD;
    while exp > 0 {
        if exp & 1 == 1 {
            result = result * base % MOD;
        }
        base = base * base % MOD;
        exp >>= 1;
    }
    result
}

fn ntt(a: &mut [u64], invert: bool) {
    let n = a.len();
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j ^= bit;
        if i < j {
            a.swap(i, j);
        }
    }

    let mut len = 2;
    while len <= n {
        let mut w = pow_mod(ROOT, (MOD - 1) / len as u64);
        if invert {
            w = pow_mod(w, MOD - 2);
        }
        let half = len / 2;
        for start in (0..n).step_by(len) {
            let mut wk = 1;
            for k in 0..half {
                let u = a[start + k];
                let v = a[start + k + half] * wk % MOD;
                a[start + k] = (u + v) % MOD;
                a[start + k + half] = (u + MOD - v) % MOD;
                wk = wk * w % MOD;
            }
        }
        len <<= 1;
    }

    if invert {
        let n_inv = pow_mod(n as u64, MOD - 2);
        for x in a.iter_mut() {
            *x = *x * n_inv % MOD;
        }
    }
}

const COLORS: [u8; 6] = [b'r', b'o', b'y', b'g', b'b', b'v'];

fn bad_distances(s: &[u8]) -> Vec<bool> {
    let n = s.len();
    let size = (2 * n).next_power_of_two();
    let mut acc = vec![0u64; size];
    let mut add_autocorr = |is_hit: &dyn Fn(u8) -> bool, subtract: bool| {
        let mut fwd = vec![0u64; size];
        let mut rev = vec![0u64; size];
        for (i, &c) in s.iter().enumerate() {
            if is_hit(c) {
                fwd[i] = 1;
                rev[n - 1 - i] = 1;
            }
        }
        ntt(&mut fwd, false);
        ntt(&mut rev, false);
        for k in 0..size {
            let prod = fwd[k] * rev[k] % MOD;
            acc[k] = if subtract {
                (acc[k] + MOD - prod) % MOD
            } else {
                (acc[k] + prod) % MOD
            }
        }
    };
    add_autocorr(&|c| c != b'?', false);
    for &color in &COLORS {
        add_autocorr(&move |c| c == color, true);
    }
    ntt(&mut acc, true);
    let mut bad = vec![false; n];
    for d in 1..n {
        bad[d] = acc[n - 1 - d] != 0;
    }
    bad
}

fn min_instructions_fast(barcode: &[u8]) -> usize {
    let n = barcode.len();
    if n == 0 {
        return 1;
    }
    let bad = bad_distances(barcode);
    (1..=n)
        .find(|&p| (p..n).step_by(p).all(|d| !bad[d]))
        .unwrap_or(n)
}

fn part2(input: &str) -> usize {
    let barcode: Vec<u8> = input.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    min_instructions_fast(&barcode)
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
    println!("Part 2: {}", part2(&input));
}
