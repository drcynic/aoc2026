use std::{collections::HashMap, fs};

use itertools::Itertools;

fn main() {
    let waypoints = "roygbvroygbv".as_bytes();
    let mut dists = HashMap::new();
    for i in 0..waypoints.len() {
        for j in i + 1..waypoints.len() {
            let dist = j - i;
            dists.insert((waypoints[i], waypoints[j]), dist);
        }
    }

    let program = fs::read_to_string("input2.txt").unwrap().trim().to_string();
    let program = program.as_bytes();
    let mut current = b'r';
    let mut total_dist = 0;
    for i in 0..program.len() {
        total_dist += dists.get(&(current, program[i])).unwrap();
        current = program[i];
    }
    println!("{}", total_dist);

    // we start on 'r' so all r entries are sixers, for each other waypoint there is one fiver and the rest are sixers
    // so simply use the length
    let total_dist = (fs::read_to_string("input2.txt").unwrap().trim().as_bytes().len() - 5) * 6 + 5 * 5;
    println!("{}", total_dist);
}
