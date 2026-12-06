use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
};

use itertools::Itertools;
use nalgebra::{Matrix2x3, Matrix3, Vector3};

fn main() {
    let connections = fs::read_to_string("input2.txt")
        .unwrap()
        .trim()
        .lines()
        .flat_map(|line| {
            let (l, r) = line.split_once('-').unwrap();
            let s = l.parse::<usize>().unwrap();
            r.split(',').map(|e| e.parse::<usize>().unwrap()).map(move |e| (s, e.clone()))
        })
        .fold(BTreeMap::new(), |mut map, (s, e)| {
            map.entry(s).or_insert_with(|| BTreeSet::new()).insert(e);
            map.entry(e).or_insert_with(|| BTreeSet::new()).insert(s);
            map
        });
    let mut corners = connections.iter().filter(|(_, v)| v.len() == 2).collect::<Vec<_>>();
    let edges = connections.iter().filter(|(_, v)| v.len() == 3).collect::<Vec<_>>();
    let mut fills = connections.iter().filter(|(_, v)| v.len() == 4).collect::<BTreeSet<_>>();

    // pick 1st corner and place it left/lower go right with matching edges until right/lower is reached
    let lower_left = corners[0];
    corners.remove(0);
    let mut row: Vec<usize> = Vec::new();
    let mut current = *lower_left.0;
    row.push(current);
    let cons = edges.iter().filter(|e| e.1.contains(&current)).collect::<Vec<_>>();
    let mut prev = current;
    current = *cons[0].0; // just pick arbitrary dir
    row.push(current);
    loop {
        if let Ok(con) = edges.iter().filter(|e| e.1.contains(&current) && *e.0 != prev).exactly_one() {
            prev = current;
            current = *con.0;
            row.push(current);
        } else {
            let corner = corners
                .iter()
                .filter(|c| c.1.contains(&current) && *c.0 != prev)
                .exactly_one()
                .unwrap();
            row.push(*corner.0);
            break;
        }
    }
    let mut grid = vec![vec![0usize; row.len()]; row.len()];
    grid[0] = row;

    // left lower -> left upper
    let mut current = *lower_left.0;
    let cons = edges.iter().filter(|e| e.1.contains(&current)).collect::<Vec<_>>();
    let mut prev = current;
    current = *cons[1].0; // the other one
    let mut idx = 1;
    grid[idx][0] = current;
    loop {
        idx += 1;
        if let Ok(con) = edges.iter().filter(|e| e.1.contains(&current) && *e.0 != prev).exactly_one() {
            prev = current;
            current = *con.0;
            grid[idx][0] = current;
        } else {
            let corner = corners
                .iter()
                .filter(|c| c.1.contains(&current) && *c.0 != prev)
                .exactly_one()
                .unwrap();
            grid[idx][0] = *corner.0;
            break;
        }
    }

    // start filling the left lower triangle of the grid until we reach the center element
    // for y in 1..grid.len() - 1 {
    // for x in 1..=y {
    for diag in 1..grid.len() - 1 {
        let mut pos = (1usize, diag);
        while pos.1 != 0 {
            let (x, y) = pos;
            let f = *fills
                .iter()
                .filter(|e| e.1.contains(&grid[y - 1][x]) && e.1.contains(&grid[y][x - 1]))
                .exactly_one()
                .unwrap();
            grid[y][x] = *f.0;
            fills.remove(&f);
            pos = (x + 1, y - 1);
        }
    }
    println!("part1: {}", grid[grid.len() / 2][grid.len() / 2]);

    // fill rest of grid (upper right triangle, x + y >= n) row by row:
    // left and lower neighbor are already placed, their only common unplaced neighbor is the cell
    let n = grid.len();
    let mut placed = grid.iter().flatten().copied().filter(|&e| e != 0).collect::<BTreeSet<_>>();
    for y in 1..n {
        for x in (n - y).max(1)..n {
            let (below, left) = (grid[y - 1][x], grid[y][x - 1]);
            let (&node, _) = connections
                .iter()
                .filter(|(k, v)| !placed.contains(*k) && v.contains(&below) && v.contains(&left))
                .exactly_one()
                .unwrap();
            grid[y][x] = node;
            placed.insert(node);
        }
    }

    // positions (x, y) of the values 1, 2, 3 in the grid
    let found = [1usize, 2, 3]
        .into_iter()
        .filter_map(|v| {
            grid.iter()
                .enumerate()
                .find_map(|(y, row)| row.iter().position(|&e| e == v).map(|x| (v, (x, y))))
        })
        .collect::<Vec<_>>();

    // transformation own -> target coords: p_new = m · (p_old, 1)
    let targets = [(1usize, (47i64, 30i64)), (2, (29, 59)), (3, (56, 35))];
    let pos = |v: usize| {
        let &(_, (x, y)) = found.iter().find(|p| p.0 == v).unwrap();
        (x as i64, y as i64)
    };
    let src = targets.map(|(v, _)| pos(v));
    let dst = targets.map(|(_, t)| t);
    let new_t_old = solve_transform(src, dst);

    // transform 2026 into target coords
    let (x, y) = grid
        .iter()
        .enumerate()
        .find_map(|(y, row)| row.iter().position(|&e| e == 2026).map(|x| (x as i64, y as i64)))
        .unwrap();
    let new_p = new_t_old * Vector3::new(x, y, 1);
    println!("part2: 2026 ({}, {}) -> {},{}", x, y, new_p.x, new_p.y);
}

fn solve_transform(src: [(i64, i64); 3], dst: [(i64, i64); 3]) -> Matrix2x3<i64> {
    let s = Matrix3::from_fn(|r, c| [src[c].0, src[c].1, 1][r] as f64);
    let d = Matrix2x3::from_fn(|r, c| [dst[c].0, dst[c].1][r] as f64);
    (d * s.try_inverse().unwrap()).map(|v| v.round() as i64)
}
