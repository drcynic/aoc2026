use std::fs;

fn main() {
    let grid: Vec<Vec<bool>> = fs::read_to_string("input2.txt")
        .unwrap()
        .trim()
        .lines()
        .map(|l| l.chars().map(|ch| ch == '#').collect())
        .collect();
    println!("w: {}, h: {}", grid[0].len(), grid.len());
    let is_tree = |row: usize, col: usize| grid.get(row).and_then(|r| r.get(col)).copied().unwrap_or(false);

    let num_squares = grid
        .iter()
        .enumerate()
        .map(|(row_idx, row)| {
            let mut row_squares = 0;
            for us in 0..row.len() {
                if !row[us] {
                    continue;
                }
                for ue in us + 1..row.len() {
                    if !row[ue] {
                        continue;
                    }
                    let lw = row_idx + (ue - us);
                    if is_tree(lw, us) && is_tree(lw, ue) {
                        row_squares += 1;
                    }
                }
            }
            row_squares
        })
        .sum::<usize>();
    println!("part1: {}", num_squares);

    let is_tree = |row: usize, col: usize| grid.get(row).and_then(|r| r.get(col)).copied().unwrap_or(false);
    let grid_size = grid.len();
    let num_rot_squares = grid
        .iter()
        .enumerate()
        .map(|(row_idx, row)| {
            let mut row_squares = 0;
            for us in 0..row.len() {
                if !row[us] {
                    continue;
                }
                // grid aligned - like in part1
                for ue in us + 1..row.len() {
                    if !row[ue] {
                        continue;
                    }
                    let lw = row_idx + (ue - us);
                    if is_tree(lw, us) && is_tree(lw, ue) {
                        row_squares += 1;
                    }
                }

                // additionally the rotated ones
                if us == 0 || us == row.len() - 1 {
                    continue;
                }
                // search the region spanned by leftupper: us + 1/row_idx + 1 to rightlower grid_size-1/row_idx
                // rotated upper end points and use the deltas to if both rotated bottom points match for a square
                let sxs = us + 1;
                let sxe = grid_size - 1;
                let sys = row_idx + 1;
                let sye = (row_idx + us).min(grid_size - 1);
                for sy in sys..=sye {
                    for sx in sxs..=sxe {
                        if grid[sy][sx] {
                            let dx = sx - us;
                            let dy = sy - row_idx;
                            let le_row = sy + dx;
                            let le_col = sx - dy;
                            let ls_row = le_row - dy;
                            let ls_col = le_col - dx;
                            if le_row >= grid_size || le_col >= grid_size || ls_row >= grid_size || ls_col >= grid_size {
                                continue;
                            }
                            if grid[sy][sx] && grid[le_row][le_col] && grid[ls_row][ls_col] {
                                row_squares += 1;
                            }
                        }
                    }
                }
            }
            row_squares
        })
        .sum::<usize>();
    println!("part2: {}", num_rot_squares);
}
