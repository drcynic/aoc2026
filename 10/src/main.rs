use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, HashSet, VecDeque},
    fs,
};

use itertools::Itertools;

type Grid = Vec<Vec<u8>>;

fn main() {
    let grids = fs::read_to_string("input2.txt")
        .unwrap()
        .trim()
        .split("\n\n")
        .map(|s| s.to_string())
        .collect_vec();
    let grids = grids
        .iter()
        .map(|g| {
            let rows = g.lines().map(|l| l.as_bytes()).collect_vec();
            let width = rows[0].len();
            let mut borders = rows[1].iter().positions(|&c| c == b'@').map(|col| col - 1).collect_vec();
            borders.push(width - 1);
            borders
                .iter()
                .tuple_windows()
                .map(|(&left, &right)| rows.iter().map(|row| row[left..=right].to_vec()).collect_vec())
                .collect_vec()
        })
        .collect_vec();

    let part1 = grids.iter().map(|sg| sg.iter().map(|g| bfs(g)).sum::<usize>()).product::<usize>();
    println!("part 1: {}", part1);

    let part2 = grids.iter().map(|sg| a_star_parallel(sg)).product::<usize>();
    println!("part 2: {}", part2);
}

// Uh, A* was the only search that was reasonably fast for part2! the heuristic is the largest single distance of an '@' to its 'S'.
fn a_star_parallel(grids: &[Grid]) -> usize {
    let start = grids.iter().map(|g| find_char_pos(g, b'@')).collect_vec();
    let target = grids.iter().map(|g| find_char_pos(g, b'S')).collect_vec();
    let distances = grids.iter().map(distances_to_target).collect_vec();
    let heuristic = |positions: &Vec<(usize, usize)>| {
        positions
            .iter()
            .zip(&distances)
            .map(|(&(row, col), dist)| dist[row][col])
            .max()
            .unwrap()
    };

    // Fewest steps found so far for each state.
    let mut best = HashMap::from([(start.clone(), 0)]);
    let mut queue = BinaryHeap::from([Reverse((heuristic(&start), 0, start))]);
    while let Some(Reverse((_, steps, positions))) = queue.pop() {
        if positions == target {
            return steps;
        }
        if steps > best[&positions] {
            continue;
        }
        for (dr, dc) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
            let next = positions
                .iter()
                .zip(grids)
                .map(|(&(row, col), grid)| {
                    let moved = (row.wrapping_add_signed(dr), col.wrapping_add_signed(dc));
                    if grid[moved.0][moved.1] == b'#' { (row, col) } else { moved }
                })
                .collect_vec();
            if best.get(&next).is_none_or(|&known| steps + 1 < known) {
                best.insert(next.clone(), steps + 1);
                queue.push(Reverse((steps + 1 + heuristic(&next), steps + 1, next)));
            }
        }
    }
    unreachable!("no common path for all sub grids");
}

// Distance of every cell to the 'S' of the grid (usize::MAX for walls and unreachable cells).
fn distances_to_target(grid: &Grid) -> Vec<Vec<usize>> {
    let target = find_char_pos(grid, b'S');
    let mut distances = vec![vec![usize::MAX; grid[0].len()]; grid.len()];
    distances[target.0][target.1] = 0;
    let mut queue = VecDeque::from([target]);
    while let Some((row, col)) = queue.pop_front() {
        // Sub grids are surrounded by walls, so the neighbours never leave the grid.
        for next in [(row - 1, col), (row + 1, col), (row, col - 1), (row, col + 1)] {
            if grid[next.0][next.1] != b'#' && distances[next.0][next.1] == usize::MAX {
                distances[next.0][next.1] = distances[row][col] + 1;
                queue.push_back(next);
            }
        }
    }
    distances
}

fn find_char_pos(grid: &Grid, char: u8) -> (usize, usize) {
    grid.iter()
        .enumerate()
        .find_map(|(row, cells)| cells.iter().position(|&c| c == char).map(|col| (row, col)))
        .unwrap()
}

fn bfs(grid: &Grid) -> usize {
    let start = find_char_pos(grid, b'@');
    let mut visited = HashSet::from([start]);
    let mut queue = VecDeque::from([(start, 0)]);
    while let Some(((row, col), steps)) = queue.pop_front() {
        if grid[row][col] == b'S' {
            return steps;
        }
        // Sub grids are surrounded by walls, so the neighbours never leave the grid.
        for next in [(row - 1, col), (row + 1, col), (row, col - 1), (row, col + 1)] {
            if grid[next.0][next.1] != b'#' && visited.insert(next) {
                queue.push_back((next, steps + 1));
            }
        }
    }
    100000000
}
