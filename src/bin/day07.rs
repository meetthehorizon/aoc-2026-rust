use std::collections::HashMap;

use aoc_2026_rust::frac::Frac;

fn parse_coord(s: &str) -> (Frac, Frac) {
    let (x, y) = s.split_once(',').unwrap();
    let x = x.parse::<i64>().unwrap();
    let y = y.parse::<i64>().unwrap();

    (Frac::from(x), Frac::from(y))
}

fn main() {
    let input = std::fs::read_to_string("day07.txt").expect("no day07.txt");
    let mut num_nodes = 0usize;
    let mut num_rules = 0usize;

    let mut hash: HashMap<&str, usize> = HashMap::new();
    let mut matrix_vals: HashMap<(usize, usize), Frac> = HashMap::new();

    let mut v: Vec<(Frac, Frac)> = Vec::new();

    fn intern<'a>(h: &mut HashMap<&'a str, usize>, name: &'a str, next: &mut usize) -> usize {
        *h.entry(name).or_insert_with(|| {
            let i = *next;
            *next += 1;
            i
        })
    }

    for line in input.lines().map(|l| l.trim()).filter(|l| !l.is_empty()) {
        let tokens: Vec<&str> = line.split_whitespace().collect();
        if tokens[2] == "at" {
            let a = tokens[0];
            let (x, y) = parse_coord(tokens[3]);
            let ia = intern(&mut hash, a, &mut num_nodes);

            matrix_vals.insert((num_rules, ia), Frac::from(1));
            v.push((x, y));
        } else if tokens[2] == "between" {
            let (a, b, c) = (tokens[0], tokens[3], tokens[5]);

            let ia = intern(&mut hash, a, &mut num_nodes);
            let ib = intern(&mut hash, b, &mut num_nodes);
            let ic = intern(&mut hash, c, &mut num_nodes);

            matrix_vals.insert((num_rules, ia), Frac::from(2));
            matrix_vals.insert((num_rules, ib), Frac::from(-1));
            matrix_vals.insert((num_rules, ic), Frac::from(-1));
            v.push((Frac::from(0), Frac::from(0)));
        } else {
            let (a, b) = (tokens[0], tokens[4]);
            let (dx, dy) = parse_coord(tokens[2]);

            let ia = intern(&mut hash, a, &mut num_nodes);
            let ib = intern(&mut hash, b, &mut num_nodes);

            matrix_vals.insert((num_rules, ia), Frac::from(1));
            matrix_vals.insert((num_rules, ib), Frac::from(-1));
            v.push((dx, dy));
        }

        num_rules += 1;
    }

    let mut mat: Vec<Vec<Frac>> = vec![vec![Frac::from(0); num_nodes + 2]; num_rules];
    let mut pivot_row = vec![None; num_nodes];

    for (i, (x, y)) in v.iter().enumerate() {
        mat[i][num_nodes] = *x;
        mat[i][num_nodes + 1] = *y;
    }
    for ((i, j), val) in &matrix_vals {
        mat[*i][*j] = *val;
    }

    let mut r = 0;
    for k in 0..num_nodes {
        let Some(piv) = (r..num_rules).find(|&i| mat[i][k] != Frac::from(0)) else {
            continue;
        };
        mat.swap(r, piv);
        pivot_row[k] = Some(r);
        let p = mat[r][k];

        for cell in &mut mat[r] {
            *cell = *cell / p;
        }
        for i in 0..num_rules {
            if i == r {
                continue;
            }
            let f = mat[i][k];
            if f == Frac::from(0) {
                continue;
            }

            #[allow(clippy::needless_range_loop)]
            for j in 0..num_nodes + 2 {
                mat[i][j] = mat[i][j] - f * mat[r][j];
            }
        }
        r += 1;
    }

    for target in ["SHOVEL", "X"] {
        let idx = hash[target];
        match pivot_row[idx] {
            None => println!("{target}: free variable, no unique position"),
            Some(row) => {
                let clean =
                    (0..num_nodes).all(|j| pivot_row[j].is_some() || mat[row][j] == Frac::from(0));
                if !clean {
                    println!("{target}: depends on free variables, not unique");
                    continue;
                }
                let x = mat[row][num_nodes];
                let y = mat[row][num_nodes + 1];
                println!("{target}: {x} {y}");
            }
        }
    }
}
