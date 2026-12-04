use std::fs;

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
    (1..=barcode.len())
        .find(|&l| (0..l).all(|idx| column_ok(idx, l, barcode)))
        .unwrap_or(0)
}

fn column_ok(idx: usize, l: usize, barcode: &[u8]) -> bool {
    let Some(&c) = barcode[idx..].iter().step_by(l).find(|&&b| b != b'?') else {
        return true; // only ? so solution valid
    };
    barcode[idx..].iter().step_by(l).all(|&b| b == c || b == b'?')
}
