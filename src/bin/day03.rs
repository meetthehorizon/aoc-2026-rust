fn main() {
    let input = std::fs::read_to_string("day03.txt").expect("no day03.txt");

    let grid: Vec<Vec<bool>> = input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.chars().map(|c| c == '#').collect())
        .collect();

    let h = grid.len();
    let w = grid[0].len();

    let mut count = 0;
    for r in 0..h {
        for c in 0..w {
            if !grid[r][c] {
                continue;
            }
            let max_s = (h - r - 1).min(w - c - 1);
            for s in 1..=max_s {
                if grid[r + s][c] && grid[r + s][c + s] && grid[r][c + s] {
                    count += 1;
                }
            }
        }
    }
    println!("Part 1: {count}");

    let h = h as i32;
    let w = w as i32;
    let mut count = 0;
    for r in 0..h {
        for c in 0..w {
            if !is_tree(&grid, r, c) {
                continue;
            }
            for dx in 1..=(h - 1 - r).min(w - 1 - c) {
                for dy in 0..=r.min(w - 1 - c - dx) {
                    if is_tree(&grid, r + dx, c + dy)
                        && is_tree(&grid, r - dy, c + dx)
                        && is_tree(&grid, r + dx - dy, c + dy + dx)
                    {
                        count += 1;
                    }
                }
            }
        }
    }
    println!("Part 2: {count}");
}

fn is_tree(grid: &[Vec<bool>], r: i32, c: i32) -> bool {
    if r < 0 || c < 0 {
        return false;
    }
    let (r, c) = (r as usize, c as usize);
    grid.get(r)
        .and_then(|row| row.get(c))
        .copied()
        .unwrap_or(false)
}
