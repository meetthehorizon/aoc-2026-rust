use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, HashSet, VecDeque},
    fs::read_to_string,
};

type Pos = (usize, usize);
type State = Vec<Pos>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tile {
    Path,
    Crystal,
    Robot,
    Shelter,
}

impl Tile {
    pub fn parse(c: u8) -> Tile {
        match c {
            b'.' => Tile::Path,
            b'#' => Tile::Crystal,
            b'@' => Tile::Robot,
            b'S' => Tile::Shelter,
            other => panic!("bad tile byte: {other}"),
        }
    }
}

const UP: u64 = 1 << 0;
const RIGHT: u64 = 1 << 16;
const DOWN: u64 = 1 << 32;
const LEFT: u64 = 1 << 48;
const DIRS: [(isize, isize, u64); 4] = [(-1, 0, UP), (1, 0, DOWN), (0, -1, LEFT), (0, 1, RIGHT)];

fn heuristic_to_directions(val: u64) -> [usize; 4] {
    const MASK: u64 = (1 << 16) - 1;
    [
        ((val) & MASK) as usize,
        ((val >> 16) & MASK) as usize,
        ((val >> 32) & MASK) as usize,
        ((val >> 48) & MASK) as usize,
    ]
}

struct Region {
    grid: Vec<Vec<Tile>>,
    heuristic: HashMap<Pos, u64>,
    start: State,
    goal: State,
}

impl Region {
    fn w(&self) -> usize {
        self.grid.len()
    }
    fn h(&self) -> usize {
        self.grid[0].len()
    }

    fn get(&self, (r, c): Pos) -> Option<&Tile> {
        self.grid.get(r)?.get(c)
    }

    fn valid_pos(&self, r: isize, c: isize) -> bool {
        r >= 0 && c >= 0 && r < self.w() as isize && c < self.h() as isize && {
            let (nr, nc) = (r as usize, c as usize);
            !matches!(self.get((nr, nc)), Some(Tile::Crystal))
        }
    }

    fn neighbours(&self, (r, c): Pos) -> impl Iterator<Item = (Pos, u64)> + '_ {
        DIRS.iter().filter_map(move |&(dr, dc, dir)| {
            let (nr, nc) = (r as isize + dr, c as isize + dc);
            (self.valid_pos(nr, nc)).then_some(((nr as usize, nc as usize), dir))
        })
    }

    fn successors(&self, s: &State) -> impl Iterator<Item = (State, usize)> + '_ {
        let s = s.clone();
        DIRS.iter().map(move |&(dr, dc, _)| {
            let mut next = s.clone();
            for p in &mut next {
                let (nr, nc) = (p.0 as isize + dr, p.1 as isize + dc);
                if self.valid_pos(nr, nc) {
                    *p = (nr as usize, nc as usize);
                }
            }
            next.sort_unstable();
            (next, 1)
        })
    }

    fn init_heurisitic(&mut self) {
        let mut q: VecDeque<Pos> = VecDeque::from(self.goal.clone());
        while let Some(p) = q.pop_front() {
            let d: u64 = *self.heuristic.entry(p).or_insert(0);
            let unset_neighbours: Vec<(Pos, u64)> = self
                .neighbours(p)
                .filter(|(np, _)| !self.heuristic.contains_key(np))
                .collect();

            for (np, dir) in unset_neighbours {
                q.push_back(np);
                self.heuristic.insert(np, d + dir);
            }
        }
    }

    fn heuristic(&self, s: &State) -> usize {
        let mut dir_max = [0usize; 4];
        for p in s {
            let dir = heuristic_to_directions(*self.heuristic.get(p).unwrap());
            for i in 0..4 {
                dir_max[i] = dir_max[i].max(dir[i]);
            }
        }
        dir_max.iter().sum()
    }

    fn min_cost(&self, start: State, goal: &State) -> Option<usize> {
        let mut open: BinaryHeap<Reverse<(usize, usize, State)>> = BinaryHeap::new();
        let mut g: HashMap<State, usize> = HashMap::new();
        let mut closed: HashSet<State> = HashSet::new();

        g.insert(start.clone(), 0);
        open.push(Reverse((self.heuristic(&start), 0, start)));

        while let Some(Reverse((_, g_cur, n))) = open.pop() {
            if closed.contains(&n) {
                continue;
            } // stale or finalized
            if n.iter().all(|pos| goal.contains(pos)) {
                return Some(g_cur);
            }
            closed.insert(n.clone());
            for (n2, cost) in self.successors(&n) {
                if closed.contains(&n2) {
                    continue;
                }
                let g2 = g_cur + cost;
                if g2 < g.get(&n2).copied().unwrap_or(usize::MAX) {
                    g.insert(n2.clone(), g2);
                    open.push(Reverse((g2 + self.heuristic(&n2), g2, n2)));
                }
            }
        }

        None
    }

    pub fn parse(s: &str) -> Region {
        let mut grid: Vec<Vec<Tile>> = Vec::new();
        let mut start: State = Vec::new();
        let mut end: State = Vec::new();

        for (i, row) in s.lines().filter(|l| !l.trim().is_empty()).enumerate() {
            let grid_row = grid.push_mut(Vec::new());
            for (j, tile_char) in row.bytes().enumerate() {
                let tile = Tile::parse(tile_char);
                grid_row.push(tile);
                match tile {
                    Tile::Robot => {
                        start.push((i, j));
                    }
                    Tile::Shelter => {
                        end.push((i, j));
                    }
                    _ => {}
                }
            }
        }

        start.sort_unstable();
        end.sort_unstable();

        let mut r = Region {
            grid,
            heuristic: HashMap::new(),
            start,
            goal: end,
        };
        r.init_heurisitic();
        r
    }

    pub fn solve_independent(&self) -> usize {
        self.start
            .iter()
            .filter_map(|&robot| self.min_cost(vec![robot], &self.goal))
            .sum()
    }

    pub fn solve_broadcast(&self) -> Option<usize> {
        self.min_cost(self.start.clone(), &self.goal)
    }
}

fn parse(input: &str) -> Vec<Region> {
    let mut regions: Vec<Region> = Vec::new();
    for region in input.split("\n\n") {
        regions.push(Region::parse(region));
    }
    regions
}

fn main() {
    let input = read_to_string("day10.txt").unwrap();
    let regions = parse(&input);

    let answer: usize = regions.iter().map(|r| r.solve_independent()).product();
    println!("{answer}");

    let answer: usize = regions.iter().filter_map(|r| r.solve_broadcast()).product();
    println!("{answer}");
}
