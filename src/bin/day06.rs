use std::collections::HashMap;
use std::collections::VecDeque;
use std::collections::hash_map::Entry;

use aoc_2026_rust::frac::Frac;

fn main() {
    let input = std::fs::read_to_string("day06.txt").expect("no day06.txt");

    let mut adj: HashMap<usize, Vec<usize>> = HashMap::new();
    for line in input.lines().filter(|l| !l.trim().is_empty()) {
        let (u, vertices) = line.split_once('-').unwrap();
        let u = u.parse::<usize>().unwrap();
        let vertices: Vec<usize> = vertices
            .split(',')
            .map(|v| v.parse::<usize>().unwrap())
            .collect();

        for v in vertices {
            adj.entry(u).or_default().push(v);
            adj.entry(v).or_default().push(u);
        }
    }

    let num_nodes = adj.len();
    let len_side = num_nodes.isqrt();

    let corners: Vec<usize> = adj
        .iter()
        .filter(|(_, us)| us.len() == 2)
        .map(|(&v, _)| v)
        .collect();

    let corner = corners[0];
    let dist_corner = bfs(&adj, corner);

    let opp_corner = dist_corner
        .iter()
        .find(|(_, d)| **d == 2 * (len_side - 1))
        .map(|(&k, _)| k)
        .unwrap();
    let adj_corner = if corners[1] == opp_corner {
        corners[2]
    } else {
        corners[1]
    };

    let dist_adj_corner = bfs(&adj, adj_corner);
    for &i in adj.keys() {
        if let Some(&dc) = dist_corner.get(&i)
            && dc == (len_side - 1)
            && let Some(&dac) = dist_adj_corner.get(&i)
            && dac == (len_side - 1)
        {
            println!("{i}");
        }
    }

    let (p1, p2, p3, pt) = (1usize, 2usize, 3usize, 2026usize);

    let (rx1, ry1) = (Frac::from(47), Frac::from(30));
    let (rx2, ry2) = (Frac::from(29), Frac::from(59));
    let (rx3, ry3) = (Frac::from(56), Frac::from(35));

    let (x1, y1) = position(&p1, len_side, &dist_corner, &dist_adj_corner);
    let (x2, y2) = position(&p2, len_side, &dist_corner, &dist_adj_corner);
    let (x3, y3) = position(&p3, len_side, &dist_corner, &dist_adj_corner);
    let (xt, yt) = position(&pt, len_side, &dist_corner, &dist_adj_corner);

    let (a0, a1) = solve2(
        [Frac::from(x1 - x2), Frac::from(x2 - x3)],
        [Frac::from(y1 - y2), Frac::from(y2 - y3)],
        [rx1 - rx2, rx2 - rx3],
    )
    .unwrap();
    let (b0, b1) = solve2(
        [Frac::from(x1 - x2), Frac::from(x2 - x3)],
        [Frac::from(y1 - y2), Frac::from(y2 - y3)],
        [ry1 - ry2, ry2 - ry3],
    )
    .unwrap();

    let (rxt, ryt) = (
        rx1 + a0 * Frac::from(xt - x1) + a1 * Frac::from(yt - y1),
        ry1 + b0 * Frac::from(xt - x1) + b1 * Frac::from(yt - y1),
    );

    println!("{rxt} {ryt}");
}

fn solve2(a: [Frac; 2], b: [Frac; 2], c: [Frac; 2]) -> Option<(Frac, Frac)> {
    let det = a[0] * b[1] - a[1] * b[0];
    if det == Frac::from(0) {
        return None;
    }

    let dx = c[0] * b[1] - c[1] * b[0];
    let dy = a[0] * c[1] - a[1] * c[0];

    Some((dx / det, dy / det))
}

fn position(
    v: &usize,
    len_side: usize,
    dist: &HashMap<usize, usize>,
    dist_adj: &HashMap<usize, usize>,
) -> (i64, i64) {
    (
        (dist[v] + dist_adj[v] - len_side).div_ceil(2) as i64,
        (((dist[v] + len_side) - (dist_adj[v] + 1)) / 2) as i64,
    )
}

fn bfs(adj: &HashMap<usize, Vec<usize>>, start: usize) -> HashMap<usize, usize> {
    let mut dist = HashMap::new();
    let mut q = VecDeque::from([start]);
    dist.insert(start, 0);
    while let Some(u) = q.pop_front() {
        let d = dist[&u];
        for &v in &adj[&u] {
            if let Entry::Vacant(e) = dist.entry(v) {
                e.insert(d + 1);
                q.push_back(v);
            }
        }
    }
    dist
}
