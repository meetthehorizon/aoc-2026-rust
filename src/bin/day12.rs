use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
use std::fs::read_to_string;

type Legend = [[usize; 4]; 4];
type Pos = (usize, usize);
type Matrix = Vec<Vec<u8>>;

const LEVELS: usize = 10;

const UP: usize = 0;
const RIGHT: usize = 1;
const DOWN: usize = 2;
const LEFT: usize = 3;

const UNKOWN_LEGEND: Legend = [[usize::MAX; 4]; 4];

fn get_neighbours(grid: &Matrix, (r, c): Pos) -> Vec<(Pos, usize)> {
    let mut neigh: Vec<(Pos, usize)> = Vec::new();

    if r > 0 {
        neigh.push(((r - 1, c), UP));
    }
    if c > 0 {
        neigh.push(((r, c - 1), LEFT));
    }
    if r + 1 < grid.len() {
        neigh.push(((r + 1, c), DOWN));
    }
    if c + 1 < grid[0].len() {
        neigh.push(((r, c + 1), RIGHT));
    }

    neigh.retain(|&((r, c), _)| grid[r][c] != b'#');
    neigh
}

fn doorway(m: usize, wall: usize) -> Pos {
    match wall {
        UP => (0, m / 2),
        RIGHT => (m / 2, m - 1),
        DOWN => (m - 1, m / 2),
        _ => (m / 2, 0),
    }
}

fn dfs_mundane(grid: &Matrix, r: usize, c: usize, depth: usize, d: &mut [Vec<usize>]) {
    if d[r][c] != usize::MAX {
        return;
    }
    d[r][c] = depth;
    for ((nr, nc), _) in get_neighbours(grid, (r, c)) {
        dfs_mundane(grid, nr, nc, depth + 1, d);
    }
}

fn solve_mundane(mundane: &Matrix) -> Legend {
    let m = mundane.len();
    let mut dist = UNKOWN_LEGEND;
    (0..4).for_each(|a| {
        let mut d = vec![vec![usize::MAX; m]; m];
        let (sr, sc) = doorway(m, a);
        dfs_mundane(mundane, sr, sc, 0, &mut d);
        (0..4).for_each(|b| {
            let (br, bc) = doorway(m, b);
            dist[a][b] = d[br][bc];
        });
    });
    dist
}

#[derive(Debug)]
struct Room {
    recursive: Matrix,
    memo: [Option<Legend>; LEVELS],
}

impl Room {
    pub fn parse(s: &str) -> (u8, Room) {
        let arr: [&str; 3] = s
            .split("\n\n")
            .take(3)
            .collect::<Vec<_>>()
            .try_into()
            .expect("un-parsable room");

        let name = arr[0].as_bytes().get(6).cloned().unwrap();
        let recursive: Matrix = arr[1].lines().map(|s| s.bytes().collect()).collect();
        let mundane: Matrix = arr[2].lines().map(|s| s.bytes().collect()).collect();

        let mut memo: [Option<[[usize; 4]; 4]>; LEVELS] = [None; LEVELS];
        memo[0] = Some(solve_mundane(&mundane));
        (name, Room { recursive, memo })
    }
}

fn compose_room(template: &Matrix, prev: &HashMap<u8, Legend>) -> Legend {
    let n = template.len();
    let node = |r: usize, c: usize, side: usize| (r * n + c) * 4 + side;
    let total = n * n * 4;

    let mut adj: Vec<Vec<(usize, usize)>> = vec![Vec::new(); total];

    for r in 0..n {
        for c in 0..n {
            let legend = prev[&template[r][c]];
            // internal edges: traverse the sub-room from wall s to wall t
            for s in 0..4 {
                (0..4).for_each(|t| {
                    if s != t && legend[s][t] != usize::MAX {
                        adj[node(r, c, s)].push((node(r, c, t), legend[s][t]));
                    }
                });
            }
            // crossings, each added once (from the top/left cell), weight 1
            if c + 1 < n {
                adj[node(r, c, RIGHT)].push((node(r, c + 1, LEFT), 1));
                adj[node(r, c + 1, LEFT)].push((node(r, c, RIGHT), 1));
            }
            if r + 1 < n {
                adj[node(r, c, DOWN)].push((node(r + 1, c, UP), 1));
                adj[node(r + 1, c, UP)].push((node(r, c, DOWN), 1));
            }
        }
    }

    let mid = n / 2;
    let sources = [
        (0, mid, UP),
        (mid, n - 1, RIGHT),
        (n - 1, mid, DOWN),
        (mid, 0, LEFT),
    ];

    let mut dist = [[usize::MAX; 4]; 4];
    for a in 0..4 {
        let start = node(sources[a].0, sources[a].1, sources[a].2);
        let mut d = vec![usize::MAX; total];
        d[start] = 0;
        let mut heap: BinaryHeap<Reverse<(usize, usize)>> = BinaryHeap::new();
        heap.push(Reverse((0, start)));
        while let Some(Reverse((cost, u))) = heap.pop() {
            if cost > d[u] {
                continue; // stale entry
            }
            for &(v, w) in &adj[u] {
                let nd = cost.saturating_add(w);
                if nd < d[v] {
                    d[v] = nd;
                    heap.push(Reverse((nd, v)));
                }
            }
        }
        for b in 0..4 {
            dist[a][b] = d[node(sources[b].0, sources[b].1, sources[b].2)];
        }
    }
    dist
}

fn compute_levels(rooms: &mut HashMap<u8, Room>) {
    for k in 1..LEVELS {
        let prev: HashMap<u8, Legend> = rooms
            .iter()
            .map(|(&name, r)| (name, r.memo[k - 1].unwrap()))
            .collect();
        for r in rooms.values_mut() {
            r.memo[k] = Some(compose_room(&r.recursive, &prev));
        }
    }
}

fn parse(input: &str) -> HashMap<u8, Room> {
    input.split("\n\n\n").map(Room::parse).collect()
}

fn main() {
    let input = read_to_string("day12.txt").expect("no day12.txt");
    let mut rooms = parse(&input);

    compute_levels(&mut rooms);

    let answer = rooms[&b'T'].memo[9].unwrap()[LEFT][RIGHT];
    println!("{answer}");
}
