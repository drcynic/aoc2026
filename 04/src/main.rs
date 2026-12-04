use std::fs;

use itertools::Itertools;

static USED_COLORS: [u8; 6] = [b'r', b'o', b'y', b'g', b'b', b'v'];

fn main() {
    let part1 = fs::read_to_string("input2.txt")
        .unwrap()
        .trim()
        .lines()
        .map(|line| {
            let barcode = line.as_bytes();
            check_barcode(barcode)
        })
        .sum::<usize>();
    println!("part1: {:?}", part1);

    let mut barcode = fs::read_to_string("input2.txt").unwrap();
    barcode.retain(|c| !c.is_whitespace());
    let barcode = barcode.as_bytes();
    let part2 = check_barcode(barcode);

    println!("part2: {:?}", part2);
}

fn check_barcode(barcode: &[u8]) -> usize {
    for l in 1..=barcode.len() {
        let base_pattern = &barcode[..l];
        let mut check_pattern = base_pattern.to_owned();
        if dfs(0, l, base_pattern, &mut check_pattern, &barcode) {
            return l;
        }
    }
    unreachable!()
}

fn dfs(idx: usize, pattern_length: usize, base_pattern: &[u8], pattern: &mut [u8], barcode: &[u8]) -> bool {
    if idx == pattern_length {
        return true;
    }
    if base_pattern[idx] != b'?' {
        return check_following_positions(idx, pattern, pattern_length, barcode, base_pattern[idx])
            && dfs(idx + 1, pattern_length, base_pattern, pattern, barcode);
    }
    for c in USED_COLORS {
        if check_following_positions(idx, pattern, pattern_length, barcode, c)
            && dfs(idx + 1, pattern_length, base_pattern, pattern, barcode)
        {
            return true;
        }
    }
    false
}

fn check_following_positions(idx: usize, pattern: &mut [u8], pattern_length: usize, barcode: &[u8], c: u8) -> bool {
    pattern[idx] = c; //base_pattern[idx];
    let mut i2 = idx + pattern_length;
    while i2 < barcode.len() && (barcode[i2] == c || barcode[i2] == b'?') {
        i2 += pattern_length;
    }
    i2 >= barcode.len()
}
