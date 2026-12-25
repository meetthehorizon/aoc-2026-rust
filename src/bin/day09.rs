use std::{collections::VecDeque, fs::read_to_string};

const UP: u8 = 1;
const DOWN: u8 = 2;
const LEFT: u8 = 4;
const RIGHT: u8 = 8;
const UNKNOWN: u8 = UP | DOWN | LEFT | RIGHT;
const BLOCK: u8 = 0;

const VAL_TO_CHAR: [u8; 16] = [
    b'#', // 0  no connections — obstruction
    b'?', // 1  UP
    b'?', // 2  DOWN
    b'|', // 3  UP | DOWN
    b'?', // 4  LEFT
    b'J', // 5  UP | LEFT
    b'7', // 6  DOWN | LEFT
    b'?', // 7  UP | DOWN | LEFT
    b'?', // 8  RIGHT
    b'L', // 9  UP | RIGHT
    b'F', // 10 DOWN | RIGHT
    b'?', // 11 UP | DOWN | RIGHT
    b'-', // 12 LEFT | RIGHT
    b'?', // 13 UP | LEFT | RIGHT
    b'?', // 14 DOWN | LEFT | RIGHT
    b'.', // 15 all four — still undetermined
];

fn char_to_repr(c: u8) -> u8 {
    match c {
        b'#' => 0,
        b'.' => UP | DOWN | LEFT | RIGHT,
        b'|' => UP | DOWN,
        b'-' => LEFT | RIGHT,
        b'F' => DOWN | RIGHT,
        b'7' => DOWN | LEFT,
        b'L' => UP | RIGHT,
        b'J' => UP | LEFT,
        _ => panic!("not a tile: {c}"),
    }
}

fn repr_to_val(repr: u8) -> usize {
    match VAL_TO_CHAR[repr as usize] {
        b'|' => 2,
        b'-' => 3,
        b'F' => 5,
        b'7' => 7,
        b'L' => 11,
        b'J' => 13,
        _ => 0,
    }
}

fn opp(dir: u8) -> u8 {
    match dir {
        UP => DOWN,
        DOWN => UP,
        LEFT => RIGHT,
        RIGHT => LEFT,
        _ => panic!("cannot reverse {dir}"),
    }
}

fn is_set(grid: &[Vec<u8>], i: usize, j: usize) -> bool {
    grid[i][j].count_ones() == 2
}

fn get_neighbours(grid: &[Vec<u8>], i: usize, j: usize) -> Vec<(usize, usize, u8)> {
    let (w, h) = (grid.len(), grid[0].len());
    let mut near: Vec<(usize, usize, u8)> = Vec::new();

    if i > 0 {
        near.push((i - 1, j, UP))
    }
    if j > 0 {
        near.push((i, j - 1, LEFT))
    }
    if i < w - 1 {
        near.push((i + 1, j, DOWN))
    }
    if j < h - 1 {
        near.push((i, j + 1, RIGHT))
    }

    near
}

fn resolve(grid: &[Vec<u8>], i: usize, j: usize) -> Option<u8> {
    if is_set(grid, i, j) || grid[i][j] == BLOCK {
        return None;
    }

    let mut cell = BLOCK;
    let mut set_neighbour_directions: Vec<u8> = Vec::new();
    for (ni, nj, dir) in get_neighbours(grid, i, j) {
        if is_set(grid, ni, nj) {
            if opp(dir) & grid[ni][nj] != 0 {
                cell |= dir;
                set_neighbour_directions.push(dir);
            }
        } else if grid[ni][nj] != BLOCK {
            cell |= dir;
        }
    }

    if set_neighbour_directions.len() == 2 {
        cell = set_neighbour_directions[0] | set_neighbour_directions[1];
    }

    (cell.count_ones() == 2).then_some(cell)
}

const ON: u8 = 1;
const OFF: u8 = 2;

/// Fixed structure of the board: cells and the edges between open neighbours.
struct Board {
    adj: Vec<Vec<(usize, u8, usize)>>, // cell -> (edge id, dir, neighbour cell)
    edge_cells: Vec<(usize, usize)>,
    n: usize, // number of open cells = number of edges in the final loop
}

/// Search state; cloned before every guess, so backtracking is just dropping it.
#[derive(Clone)]
struct State {
    edge: Vec<u8>, // 0 unknown, ON, OFF
    deg: Vec<u8>,
    end: Vec<usize>, // for a path endpoint: the other end of its path
    on: usize,
}

impl State {
    fn set(&mut self, b: &Board, e: usize, val: u8, q: &mut Vec<usize>) -> bool {
        if self.edge[e] == val {
            return true;
        }
        if self.edge[e] != 0 {
            return false;
        }
        self.edge[e] = val;
        let (x, y) = b.edge_cells[e];
        if val == ON {
            if self.deg[x] >= 2 || self.deg[y] >= 2 {
                return false;
            }
            self.deg[x] += 1;
            self.deg[y] += 1;
            self.on += 1;
            let (ex, ey) = (self.end[x], self.end[y]);
            if ex == y {
                // closing a loop: only fine if it's the full loop
                if self.on != b.n {
                    return false;
                }
            } else {
                self.end[ex] = ey;
                self.end[ey] = ex;
            }
        }
        q.push(x);
        q.push(y);
        true
    }

    fn propagate(&mut self, b: &Board, mut q: Vec<usize>) -> bool {
        while let Some(c) = q.pop() {
            let on = self.deg[c] as usize;
            let unknown: Vec<(usize, usize)> = b.adj[c]
                .iter()
                .filter(|&&(e, _, _)| self.edge[e] == 0)
                .map(|&(e, _, v)| (e, v))
                .collect();
            if on > 2 || on + unknown.len() < 2 {
                return false;
            }
            if unknown.is_empty() {
                continue;
            }
            let fill = if on == 2 {
                Some(OFF)
            } else if on + unknown.len() == 2 {
                Some(ON)
            } else {
                None
            };
            if let Some(val) = fill {
                for &(e, _) in &unknown {
                    if !self.set(b, e, val, &mut q) {
                        return false;
                    }
                }
            } else if on == 1 && self.on + 1 < b.n {
                // an edge joining both ends of my path would close a loop too early
                for &(e, v) in &unknown {
                    if self.end[c] == v && !self.set(b, e, OFF, &mut q) {
                        return false;
                    }
                }
            }
        }
        true
    }

    fn pick_edge(&self, b: &Board) -> Option<usize> {
        let mut fallback = None;
        for c in 0..b.adj.len() {
            for &(e, _, _) in &b.adj[c] {
                if self.edge[e] == 0 {
                    if self.deg[c] == 1 {
                        return Some(e);
                    }
                    fallback.get_or_insert(e);
                }
            }
        }
        fallback
    }
}

fn solve(b: &Board, st: State) -> Option<State> {
    if st.on == b.n {
        return Some(st);
    }
    let e = st.pick_edge(b)?;
    for val in [ON, OFF] {
        let mut next = st.clone();
        let mut q = Vec::new();
        if next.set(b, e, val, &mut q)
            && next.propagate(b, q)
            && let Some(done) = solve(b, next)
        {
            return Some(done);
        }
    }
    None
}

fn part2(grid: &[Vec<u8>]) -> Option<Vec<Vec<u8>>> {
    let (h, w) = (grid.len(), grid[0].len());
    let id = |i: usize, j: usize| i * w + j;
    let mut adj = vec![Vec::new(); h * w];
    let mut edge_cells = Vec::new();
    for i in 0..h {
        for j in 0..w {
            if grid[i][j] == BLOCK {
                continue;
            }
            for (ni, nj, dir) in get_neighbours(grid, i, j) {
                if grid[ni][nj] == BLOCK || dir == UP || dir == LEFT {
                    continue; // add each edge once, from its top/left cell
                }
                let e = edge_cells.len();
                edge_cells.push((id(i, j), id(ni, nj)));
                adj[id(i, j)].push((e, dir, id(ni, nj)));
                adj[id(ni, nj)].push((e, opp(dir), id(i, j)));
            }
        }
    }
    let n = grid.iter().flatten().filter(|&&c| c != BLOCK).count();
    let b = Board { adj, edge_cells, n };
    let mut st = State {
        edge: vec![0; b.edge_cells.len()],
        deg: vec![0; h * w],
        end: (0..h * w).collect(),
        on: 0,
    };

    // tiles already known (given or from part 1) fix their edges
    let mut q: Vec<usize> = (0..h * w).filter(|&c| !b.adj[c].is_empty()).collect();
    for i in 0..h {
        for j in 0..w {
            let t = grid[i][j];
            if t == BLOCK || !is_set(grid, i, j) {
                continue;
            }
            let c = id(i, j);
            let have: u8 = b.adj[c].iter().fold(0, |m, &(_, d, _)| m | d);
            if t & !have != 0 {
                return None; // points at a wall or edge of the board
            }
            for &(e, d, _) in &b.adj[c].clone() {
                let val = if t & d != 0 { ON } else { OFF };
                if !st.set(&b, e, val, &mut q) {
                    return None;
                }
            }
        }
    }
    if !st.propagate(&b, q) {
        return None;
    }

    let st = solve(&b, st)?;
    let mut out = grid.to_vec();
    for i in 0..h {
        for j in 0..w {
            if grid[i][j] != BLOCK {
                out[i][j] = b.adj[id(i, j)]
                    .iter()
                    .filter(|&&(e, _, _)| st.edge[e] == ON)
                    .fold(0, |m, &(_, d, _)| m | d);
            }
        }
    }
    Some(out)
}

fn main() {
    let input = read_to_string("day09.txt").expect("no day09.txt");
    let mut grid: Vec<Vec<u8>> = input
        .lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .map(|l| l.bytes().map(char_to_repr).collect())
        .collect();

    let mut q: VecDeque<(usize, usize)> = VecDeque::new();
    for i in (0..grid.len()).rev() {
        for j in (0..grid[i].len()).rev() {
            if grid[i][j] != UNKNOWN {
                q.push_back((i, j));
            }

            if let Some(cell) = resolve(&grid, i, j) {
                grid[i][j] = cell;
                q.push_back((i, j));
            }
        }
    }

    while let Some((i, j)) = q.pop_front() {
        for (ni, nj, _) in get_neighbours(&grid, i, j) {
            if let Some(cell) = resolve(&grid, ni, nj) {
                grid[ni][nj] = cell;
                q.push_back((ni, nj));
            }
        }
    }

    let mut print_time: usize = 0;
    for (i, row) in grid.iter().enumerate() {
        for (j, repr) in row.iter().enumerate() {
            print_time += repr_to_val(*repr) * (1 + i + 1000 * j);
        }
    }
    println!("{print_time}");

    let grid = part2(&grid).expect("no single loop exists");
    let mut print_time: usize = 0;
    for (i, row) in grid.iter().enumerate() {
        for (j, repr) in row.iter().enumerate() {
            print_time += repr_to_val(*repr) * (1 + i + 1000 * j);
        }
    }
    println!("{print_time}");
}
