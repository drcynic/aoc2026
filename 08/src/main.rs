use std::{
    cmp::min,
    collections::{BTreeMap, BTreeSet},
    fs,
};

use itertools::Itertools;
use num::{BigRational, Zero};

fn main() {
    let seed = "abcde";
    let len = 8;

    // part1: simple string appending and picking substr
    let start = 60;
    let min_len = start + len;
    let mut phrase = seed.to_string();
    let mut n = 1;
    while phrase.len() < min_len {
        phrase.push_str(&phrase[n - 1..n - 1 + n].chars().rev().collect::<String>());
        n += 1;
    }
    println!("part1: {}", &phrase[start - 1..start - 1 + len]);

    // part2: start to large of part1 method, so trace back from target pos to seed
    let start = 100000000000060usize;
    let part2: String = (start - 1..start - 1 + len).map(|p| char_at(seed, p)).collect();
    println!("part2: {}", part2);
}

// block n (n >= 1) starts at s_n = seed_len + n(n-1)/2, has len n and is the rev of
// phrase[n-1 .. 2n-1], so phrase[s_n + j] = phrase[2n-2-j]. Map back until inside the seed.
fn char_at(seed: &str, mut p: usize) -> char {
    let seed_len = seed.len();
    while p >= seed_len {
        let d = p - seed_len;
        // largest n with n(n-1)/2 <= d
        let n = (1 + (1 + 8 * d).isqrt()) / 2;
        let j = d - n * (n - 1) / 2;
        // println!("p: {} -> block n: {}, offset j: {} -> {}", p, n, j, 2 * n - 2 - j);
        p = 2 * n - 2 - j;
    }
    seed.as_bytes()[p] as char
}
