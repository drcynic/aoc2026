use std::{collections::HashMap, fs};

use itertools::Itertools;

fn main() {
    let part1 = fs::read_to_string("input2.txt")
        .unwrap()
        .trim()
        .split("\n")
        .fold(HashMap::new(), |mut map, x| {
            let id = x.parse::<i32>().unwrap();
            map.entry(id).and_modify(|v| *v += 1).or_insert(1);
            map
        })
        .iter()
        .sorted_by(|l, r| Ord::cmp(l.1, r.1))
        .rev()
        .take(3)
        .inspect(|v| println!("{:?}", &v))
        .map(|(k, _)| k)
        .product::<i32>();
    println!("{:?}", part1);

    let part2 = fs::read_to_string("input2.txt")
        .unwrap()
        .trim()
        .split("\n")
        .fold(HashMap::new(), |mut map, x| {
            let id = x.parse::<i32>().unwrap();
            map.entry(id).and_modify(|v| *v += 1).or_insert(1);
            map
        })
        .iter()
        .sorted_by(|l, r| Ord::cmp(l.1, r.1))
        .take(3)
        .inspect(|v| println!("{:?}", &v))
        .map(|(k, _)| k)
        .product::<i32>();
    println!("{:?}", part2);
}
