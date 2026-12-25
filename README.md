# aoc-2026-rust

My solutions to Advent of Code 2026 (12 days), written in Rust to learn the language.
One binary per day, no external crates.

## Usage

Puzzle inputs are not committed (AoC asks that they not be shared). Put your own input in
the repo root as `dayNN.txt`, then:

```sh
cargo run --release --bin day07
```

Each binary prints the answers for both parts.

## Layout

```
src/
  lib.rs        # exports shared modules
  frac.rs       # Frac: exact rational arithmetic (i64 / i64, always reduced)
  bin/dayNN.rs  # one self-contained solution per day
```

## Days

| Day | Approach |
|---|---|
| 01 | Counting with a `HashMap` (entry API). |
| 02 | Modular stepping around a 6-symbol cycle. |
| 03 | Grid scan; tree check on a grid graph. |
| 04 | Smallest period of a byte string. |
| 05 | Bounded state-space expansion with `HashSet` frontiers. |
| 06 | BFS distances on a graph; 2×2 linear solve over `Frac`. |
| 07 | Name interning; Gaussian elimination over `Frac`. |
| 08 | Short search over the parsed input. |
| 09 | Constraint propagation with backtracking on a board. |
| 10 | Grid regions; A* with a precomputed heuristic. |
| 11 | Reversible instruction pipeline with range intersection; A* search. |
| 12 | Recursive room composition; Dijkstra on derived graphs with memoised levels. |

## TODO: utility extraction

Most days re-implement the same helpers. Extract them into `src/` modules (as was done
with `frac.rs`) and switch the days over. In priority order:

1. **Input** (all days): `read_day(n) -> String` and `lines(&str)` that trims and drops
   blank lines. Replaces the `read_to_string("dayNN.txt")` + filter boilerplate.
2. **`Grid<T>`** (days 3, 9, 10, 12): `parse(input, map)`, `w`, `h`, `get(pos)`,
   `in_bounds`, `neighbours(pos)` and `neighbours_dir(pos)` for 4-directional moves.
   Use `isize` arithmetic and cast after the bounds check; return iterators tied to
   `&self` (`+ '_`).
3. **Search** (days 6, 9, 10, 11, 12):
   - `bfs_dist(adj, start) -> HashMap<K, usize>`: mark visited on enqueue (day 6).
   - `dijkstra(adj, start) -> HashMap<K, usize>`: `BinaryHeap<Reverse<_>>`, skip stale
     entries, `saturating_add` (day 12).
   - `a_star(start, is_goal, successors, h) -> Option<usize>` (days 10, 11). The
     heuristic must be admissible, and consistent if a closed set is used.
4. **Grid-graph checks** (days 3, 10, 12): `component_scan(grid, passable, start) ->
   (nodes, edges)` and `is_tree(nodes, edges)` (`edges + 1 == nodes`).
5. **Parsing** (days 5–8, 11, 12): an `Interner` (`&str -> usize`, from day 7), and
   `parse_i64` / `parse_usize` that include the bad input in the panic message.
6. **Linear algebra on `Frac`** (days 6, 7): `solve2x2` and `gauss(&mut [Vec<Frac>])`
   returning pivot columns. Move into `frac.rs` or a new `linalg.rs`.
7. **Small helpers**: `counts_by(iter)` (day 1), `is_period(bytes, p)` (day 4),
   `print_matrix` showing `∞` for `usize::MAX` (day 12).

Done when every `dayNN.rs` uses the shared modules and still prints the same answers.
