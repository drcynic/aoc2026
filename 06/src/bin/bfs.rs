use nalgebra::{Matrix2x3, Matrix3, Vector3};
use std::collections::{HashMap, VecDeque};

fn main() {
    let adj = std::fs::read_to_string("input2.txt")
        .unwrap()
        .trim()
        .lines()
        .flat_map(|line| {
            let (l, r) = line.split_once('-').unwrap();
            let s = l.parse::<usize>().unwrap();
            r.split(',').map(move |e| (s, e.parse::<usize>().unwrap()))
        })
        .fold(HashMap::<usize, Vec<usize>>::new(), |mut map, (s, e)| {
            map.entry(s).or_default().push(e);
            map.entry(e).or_default().push(s);
            map
        });
    let n = adj.len().isqrt() as i64;
    // dists from one arbitrary corner using BFS
    let corner0 = *adj.keys().find(|k| adj[k].len() == 2).unwrap();
    let dists0 = bfs(&adj, corner0);
    // dists from a neighboring corner of the corner0 using BFS
    let corner1 = *adj.keys().find(|k| adj[k].len() == 2 && dists0[k] == n - 1).unwrap();
    let dists1 = bfs(&adj, corner1);
    // this gives: dist0 = x + y, dist1 = (n-1-x) + y
    // use dist0 - dist1 to solve for x and dist0 + dist1 to solve for y
    let pos: HashMap<usize, (i64, i64)> = adj
        .keys()
        .map(|&k| (k, ((dists0[&k] - dists1[&k] + n - 1) / 2, (dists0[&k] + dists1[&k] - n + 1) / 2)))
        .collect();
    let center = pos.iter().find(|(_, p)| **p == (n / 2, n / 2)).unwrap().0;
    println!("part1: {center}");

    // part2 find 2d transform from old ref frame to new ref frame
    let targets = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];
    let old_pts = Matrix3::from_fn(|r, c| [pos[&targets[c].0].0, pos[&targets[c].0].1, 1][r] as f64);
    let new_pts = Matrix2x3::from_fn(|r, c| [targets[c].1.0, targets[c].1.1][r] as f64);
    let new_t_old = (new_pts * old_pts.try_inverse().unwrap()).map(|v| v.round() as i64);
    let old_p = pos[&2026];
    let new_p = new_t_old * Vector3::new(old_p.0, old_p.1, 1);
    println!("part2: {},{}", new_p.x, new_p.y);
}

fn bfs(adj: &HashMap<usize, Vec<usize>>, start: usize) -> HashMap<usize, i64> {
    let mut dist = HashMap::from([(start, 0)]);
    let mut queue = VecDeque::from([start]);
    while let Some(v) = queue.pop_front() {
        for &w in &adj[&v] {
            if !dist.contains_key(&w) {
                dist.insert(w, dist[&v] + 1);
                queue.push_back(w);
            }
        }
    }
    dist
}
