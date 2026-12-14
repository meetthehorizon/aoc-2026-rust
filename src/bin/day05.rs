use std::collections::HashSet;

fn main() {
    let input = std::fs::read_to_string("day05.txt").expect("no day05.txt");
    let ops: Vec<Op> = input.split_whitespace().map(Op::parse).collect();

    let mut frontier = HashSet::from([0u64]);
    let mut end_results = HashSet::from([0u64]);
    for _ in 0..3 {
        let next: HashSet<u64> = frontier
            .iter()
            .flat_map(|&n| ops.iter().map(move |op| op.apply(n)))
            .collect();
        end_results.extend(&next);
        frontier = next;
    }

    let answer: u64 = end_results.iter().sum();
    println!("{answer}");

    loop {
        let prev_len = end_results.len();
        let next: HashSet<u64> = frontier
            .iter()
            .flat_map(|&n| ops.iter().map(move |op| op.apply(n)))
            .filter(|&x| x < 10000u64)
            .collect();

        end_results.extend(&next);
        if prev_len == end_results.len() {
            break;
        }
        frontier = next;
    }
    let answer: u64 = end_results.iter().sum();
    println!("{answer}")
}

enum Op {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace(u64, u64),
    Octal,
    Backspace,
}

impl Op {
    fn parse(s: &str) -> Op {
        let s = s.trim_matches(['[', ']']);

        if let Some(rest) = s.strip_prefix('*') {
            Op::Multiply(rest.parse().unwrap())
        } else if let Some(rest) = s.strip_prefix('/') {
            Op::Divide(rest.parse().unwrap())
        } else if let Some((a, b)) = s.split_once("->") {
            Op::Replace(a.parse().unwrap(), b.parse().unwrap())
        } else if s == "oct" {
            Op::Octal
        } else if s == "bksp" {
            Op::Backspace
        } else {
            Op::Append(s.parse().unwrap())
        }
    }

    fn apply(&self, n: u64) -> u64 {
        match self {
            Op::Append(d) => n * 10 + *d,
            Op::Multiply(d) => n * *d,
            Op::Divide(d) => n / *d,
            Op::Replace(a, b) => n
                .to_string()
                .replace(&a.to_string(), &b.to_string())
                .parse::<u64>()
                .unwrap(),
            Op::Octal => format!("{n:o}").parse::<u64>().unwrap(),
            Op::Backspace => n / 10,
        }
    }
}
