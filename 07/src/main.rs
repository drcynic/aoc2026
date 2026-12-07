use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
};

use itertools::Itertools;
use num::{BigRational, Zero};

#[derive(Debug)]
enum Loc {
    Defined(i64, i64),
    Between(String, String),
    OffsetTo(String, i64, i64),
}

fn main() {
    let locations = fs::read_to_string("input2.txt")
        .unwrap()
        .trim()
        .lines()
        .fold(BTreeMap::new(), |mut locations, l| {
            let parts = l.split(' ').collect::<Vec<_>>();
            if parts[2] == "at" {
                let (x, y) = parts[3].split_once(',').unwrap();
                locations.insert(
                    parts[0].to_string(),
                    Loc::Defined(x.parse::<i64>().unwrap(), y.parse::<i64>().unwrap()),
                );
            } else if parts[2] == "between" {
                locations.insert(parts[0].to_string(), Loc::Between(parts[3].to_string(), parts[5].to_string()));
            } else {
                let (x, y) = parts[2].split_once(',').unwrap();
                locations.insert(
                    parts[0].to_string(),
                    Loc::OffsetTo(parts[4].to_string(), x.parse::<i64>().unwrap(), y.parse::<i64>().unwrap()),
                );
            }
            locations
        });
    // println!("locations: {:?}", locations);
    // println!("shovel: {:?}", locations["SHOVEL"]);

    let pos = f("SHOVEL", &locations);
    println!("part1: {},{}", pos.0, pos.1);

    let input = fs::read_to_string("input2.txt").unwrap();
    let pos = part2(&input, "X");
    println!("part2: {},{}", pos.0, pos.1);
}

fn f(id: &str, locations: &BTreeMap<String, Loc>) -> (i64, i64) {
    let loc = &locations[id];
    match loc {
        Loc::Defined(x, y) => (*x, *y),
        Loc::Between(a, b) => {
            let p1 = f(&a, locations);
            let p2 = f(&b, locations);
            ((p1.0 + p2.0) / 2, (p1.1 + p2.1) / 2)
        }
        Loc::OffsetTo(id, x, y) => {
            let p = f(&id, locations);
            (p.0 + x, p.1 + y)
        }
    }
}

// represents lin eq sum(coef[i] * pos[i]) = (x, y), solved for x and y in parallal, only non zero coeffs are stored in coef
#[derive(Debug, Default)]
struct SparseRow {
    coef: BTreeMap<usize, BigRational>,
    x: BigRational,
    y: BigRational,
}

impl SparseRow {
    fn add(&mut self, col: usize, c: i64) {
        let v = self.coef.remove(&col).unwrap_or_else(BigRational::zero) + BigRational::from_integer(c.into());
        if !v.is_zero() {
            self.coef.insert(col, v);
        }
    }

    /// self -= f * other
    fn sub_scaled(&mut self, f: &BigRational, other: &SparseRow) {
        for (&k, v) in &other.coef {
            let nv = self.coef.remove(&k).unwrap_or_else(BigRational::zero) - f * v;
            if !nv.is_zero() {
                self.coef.insert(k, nv);
            }
        }
        self.x -= f * &other.x;
        self.y -= f * &other.y;
    }

    fn div(&mut self, f: &BigRational) {
        self.coef.values_mut().for_each(|v| *v /= f);
        self.x /= f;
        self.y /= f;
    }
}

// parse to lin eq
fn equations(input: &str) -> (BTreeMap<String, usize>, Vec<(Vec<(usize, i64)>, i64, i64)>) {
    let mut ids: BTreeMap<String, usize> = BTreeMap::new();
    let mut id = |s: &str| {
        let n = ids.len();
        *ids.entry(s.to_string()).or_insert(n)
    };
    let xy = |s: &str| {
        let (x, y) = s.split_once(',').unwrap();
        (x.parse::<i64>().unwrap(), y.parse::<i64>().unwrap())
    };

    let eqs = input
        .trim()
        .lines()
        .map(|l| {
            let parts = l.split(' ').collect::<Vec<_>>();
            if parts[2] == "at" {
                // A = (x, y)
                let (x, y) = xy(parts[3]);
                (vec![(id(parts[0]), 1)], x, y)
            } else if parts[2] == "between" {
                // 2A - B - C = 0
                (vec![(id(parts[0]), 2), (id(parts[3]), -1), (id(parts[5]), -1)], 0, 0)
            } else {
                // A - B = (dx, dy)
                let (x, y) = xy(parts[2]);
                (vec![(id(parts[0]), 1), (id(parts[4]), -1)], x, y)
            }
        })
        .collect();
    (ids, eqs)
}

// Gauss-Jordan elimination
fn part2(input: &str, target: &str) -> (i64, i64) {
    let (ids, eqs) = equations(input);
    let rows = eqs.into_iter().map(|(terms, x, y)| {
        let mut row = SparseRow {
            x: BigRational::from_integer(x.into()),
            y: BigRational::from_integer(y.into()),
            ..Default::default()
        };
        terms.into_iter().for_each(|(col, c)| row.add(col, c));
        row
    });

    let mut pivots: BTreeMap<usize, SparseRow> = BTreeMap::new();
    for mut row in rows {
        // eliminate all existing pivot columns from the new row
        let cols = row.coef.keys().filter(|c| pivots.contains_key(c)).copied().collect::<Vec<_>>();
        for c in cols {
            if let Some(f) = row.coef.get(&c).cloned() {
                row.sub_scaled(&f, &pivots[&c]);
            }
        }
        if row.coef.is_empty() {
            continue; // redundant
        }
        // the first remaining column becomes a new pivot
        let (&p, f) = row.coef.iter().next().unwrap();
        let f = f.clone();
        row.div(&f);
        // eliminate the new pivot column from all other pivot rows
        for other in pivots.values_mut() {
            if let Some(g) = other.coef.get(&p).cloned() {
                other.sub_scaled(&g, &row);
            }
        }
        pivots.insert(p, row);
    }

    let determined = pivots.values().filter(|r| r.coef.len() == 1).count();
    println!("unknowns: {}, rank: {}, determined: {}", ids.len(), pivots.len(), determined);

    let row = &pivots[&ids[target]];
    (row.x.to_integer().try_into().unwrap(), row.y.to_integer().try_into().unwrap())
}
