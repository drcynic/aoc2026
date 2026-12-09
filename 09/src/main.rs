use std::{collections::BTreeSet, fmt::Display, fs};

use itertools::Itertools;

#[derive(Debug, Clone)]
enum Trace {
    Obstackle,
    Damaged,
    Vert,
    Horz,
    LeftUpper,
    RightUpper,
    LeftLower,
    RightLower,
}

const CONNECTABLE_TRACES: [Trace; 6] = [
    Trace::Vert,
    Trace::Horz,
    Trace::LeftUpper,
    Trace::RightUpper,
    Trace::LeftLower,
    Trace::RightLower,
];

impl Trace {
    // Dirs this trace connects to: [east, south, west, north].
    fn connections(&self) -> [bool; 4] {
        match self {
            Trace::Obstackle | Trace::Damaged => [false, false, false, false],
            Trace::Vert => [false, true, false, true],
            Trace::Horz => [true, false, true, false],
            Trace::LeftUpper => [true, true, false, false],
            Trace::RightUpper => [false, true, true, false],
            Trace::LeftLower => [true, false, false, true],
            Trace::RightLower => [false, false, true, true],
        }
    }

    fn time_to_print(&self, row: usize, col: usize) -> usize {
        (1 + row + col * 1000)
            * match self {
                Trace::Obstackle => 0,
                Trace::Damaged => 0,
                Trace::Vert => 2,
                Trace::Horz => 3,
                Trace::LeftUpper => 5,
                Trace::RightUpper => 7,
                Trace::LeftLower => 11,
                Trace::RightLower => 13,
            }
    }
}
impl Display for Trace {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Trace::Obstackle => write!(f, "#"),
            Trace::Damaged => write!(f, "."),
            Trace::Vert => write!(f, "|"),
            Trace::Horz => write!(f, "-"),
            Trace::LeftUpper => write!(f, "F"),
            Trace::RightUpper => write!(f, "7"),
            Trace::LeftLower => write!(f, "L"),
            Trace::RightLower => write!(f, "J"),
        }
    }
}

fn main() {
    let (mut grid, mut damaged) = fs::read_to_string("input2.txt").unwrap().trim().lines().enumerate().fold(
        (Vec::new(), BTreeSet::new()),
        |(mut grid, mut damaged), (row, l)| {
            let row = l
                .chars()
                .enumerate()
                .map(|(col, c)| match c {
                    '#' => Trace::Obstackle,
                    '.' => {
                        damaged.insert((row, col));
                        Trace::Damaged
                    }
                    'F' => Trace::LeftUpper,
                    'L' => Trace::LeftLower,
                    '7' => Trace::RightUpper,
                    'J' => Trace::RightLower,
                    '-' => Trace::Horz,
                    '|' => Trace::Vert,
                    _ => unreachable!(),
                })
                .collect::<Vec<Trace>>();
            grid.push(row);
            (grid, damaged)
        },
    );
    // print_grid(&grid);

    while deduce_traces(&mut grid, &mut damaged) {}
    // print_grid(&grid);

    let part1 = grid
        .iter()
        .enumerate()
        .flat_map(|(row, l)| l.iter().enumerate().map(move |(col, trace)| trace.time_to_print(row, col)))
        .sum::<usize>();
    println!("part1: {}", part1);

    // The searched loop runs through every pos that is not an obstackle
    let loop_len = grid.iter().flatten().filter(|t| !matches!(t, Trace::Obstackle)).count();
    dfs(&mut grid, &mut damaged, loop_len);
    // print_grid(&grid);

    let part2 = grid
        .iter()
        .enumerate()
        .flat_map(|(row, l)| l.iter().enumerate().map(move |(col, trace)| trace.time_to_print(row, col)))
        .sum::<usize>();
    println!("part2: {}", part2);
}

fn deduce_traces(grid: &mut Vec<Vec<Trace>>, damaged: &mut BTreeSet<(usize, usize)>) -> bool {
    if damaged.is_empty() {
        return false;
    }
    let mut repaired = None;
    for &(drow, dcol) in damaged.iter() {
        if let Ok(trace) = fitting_traces(grid, drow, dcol).into_iter().exactly_one() {
            // only one solution possible
            grid[drow][dcol] = trace;
            repaired = Some((drow, dcol));
            break;
        }
    }

    match repaired {
        Some(pos) => {
            damaged.remove(&pos);
            true
        }
        None => false,
    }
}

// All traces that fit the neighbors of the given pos
fn fitting_traces(grid: &[Vec<Trace>], drow: usize, dcol: usize) -> Vec<Trace> {
    // For each direction [east, south, west, north]: neighbor pos if availabled and the dir index
    // on the neighbor that points back to this trace
    let neighbors = [
        (Some((drow, dcol + 1)), 2),
        (Some((drow + 1, dcol)), 3),
        (dcol.checked_sub(1).map(|c| (drow, c)), 0),
        (drow.checked_sub(1).map(|r| (r, dcol)), 1),
    ];

    // Some(true) -> must connect to existing trace,
    // Some(false) -> must not connect (border or obstackle),
    // None -> neighbor is damaged too
    let mut required = [None; 4];
    for (dir, &(pos, back)) in neighbors.iter().enumerate() {
        required[dir] = match pos.and_then(|(row, col)| grid.get(row).and_then(|l| l.get(col))) {
            None | Some(Trace::Obstackle) => Some(false),
            Some(Trace::Damaged) => None,
            Some(t) => Some(t.connections()[back]),
        };
    }

    // All traces that fit the neighbors. a known neighbor pointing at this trace has to be connected
    CONNECTABLE_TRACES
        .into_iter()
        .filter(|t| {
            let con = t.connections();
            (0..4).all(|dir| required[dir].is_none_or(|req| req == con[dir]))
        })
        .collect()
}

fn dfs(grid: &mut Vec<Vec<Trace>>, damaged: &mut BTreeSet<(usize, usize)>, loop_len: usize) -> bool {
    let damaged_before = damaged.clone();
    while deduce_traces(grid, damaged) {
        // print!(".");
    }

    // check for closed loop and if it's the big one
    if let Some(len) = damaged_before.difference(damaged).find_map(|&pos| closed_loop_len(grid, pos)) {
        return len == loop_len;
    }

    // guess the damaged tile with the fewest fitting traces
    let Some((row, col)) = damaged
        .iter()
        .copied()
        .min_by_key(|&(row, col)| fitting_traces(grid, row, col).len())
    else {
        return false;
    };
    for trace in fitting_traces(grid, row, col) {
        let (saved_grid, saved_damaged) = (grid.clone(), damaged.clone());
        grid[row][col] = trace;
        damaged.remove(&(row, col));
        match closed_loop_len(grid, (row, col)) {
            Some(len) if len == loop_len => return true,
            Some(_) => {}
            None if dfs(grid, damaged, loop_len) => return true,
            None => {}
        }
        // dead end -> reset to prev state
        *grid = saved_grid;
        *damaged = saved_damaged;
    }
    false
}

// Length of the closed loop running through start or none if it ends in a damaged tile
fn closed_loop_len(grid: &[Vec<Trace>], start: (usize, usize)) -> Option<usize> {
    let mut pos = start;
    let mut came_from = None;
    let mut len = 0;
    loop {
        let con = grid.get(pos.0)?.get(pos.1)?.connections();
        let dir = (0..4).find(|&dir| con[dir] && Some(dir) != came_from)?;
        pos = neighbor(pos, dir)?;
        came_from = Some((dir + 2) % 4);
        len += 1;
        if pos == start {
            return Some(len);
        }
    }
}

fn neighbor((row, col): (usize, usize), dir: usize) -> Option<(usize, usize)> {
    match dir {
        0 => Some((row, col + 1)),
        1 => Some((row + 1, col)),
        2 => col.checked_sub(1).map(|c| (row, c)),
        3 => row.checked_sub(1).map(|r| (r, col)),
        _ => unreachable!(),
    }
}

fn print_grid(grid: &Vec<Vec<Trace>>) {
    println!();
    for row in grid {
        for cell in row {
            print!("{}", cell);
        }
        println!();
    }
}
