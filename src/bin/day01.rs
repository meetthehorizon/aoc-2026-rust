use std::collections::HashMap;

fn main() {
    let input = std::fs::read_to_string("day01.txt").expect("no day01.txt");
    let ids: Vec<i32> = input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.parse().unwrap())
        .collect();

    let mut counts: HashMap<i32, i32> = HashMap::new();
    for id in ids {
        let c = counts.entry(id).or_insert(0);
        *c += 1;
    }

    let mut freq: Vec<(i32, i32)> = counts.into_iter().collect();
    freq.sort_by_key(|a| std::cmp::Reverse(a.1));

    let answer_part1: i32 = freq.iter().take(3).map(|&(id, _)| id).product();
    println!("{answer_part1}");

    let answer_part2: i32 = freq.iter().rev().take(3).map(|&(id, _)| id).product();
    println!("{answer_part2}");
}
