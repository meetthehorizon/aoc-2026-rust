use std::fs::read_to_string;

fn main() {
    let input = read_to_string("day08.txt").expect("no day08.txt");

    let mut seed: String = String::new();
    let mut password_start = 0usize;
    let mut password_length = 0usize;

    for line in input.lines().map(|l| l.trim()).filter(|l| !l.is_empty()) {
        match line.split_once(':').unwrap() {
            ("Seed", s) => {
                seed = s.trim().to_string();
            }
            ("Password start", n) => password_start += n.trim().parse::<usize>().unwrap(),
            ("Password length", n) => password_length = n.trim().parse().unwrap(),
            _ => {}
        }
    }

    println!(
        "{}",
        (password_start..password_start + password_length)
            .map(|i| find(&seed, i))
            .collect::<String>()
    );

    println!(
        "{}",
        (password_start..password_start + password_length)
            .map(|i| find(&seed, i + 100000000000000usize))
            .collect::<String>()
    );
}

fn find(seed: &str, mut pos: usize) -> char {
    pos -= 1;
    while pos >= seed.len() {
        let k = {
            let (mut k, mut jump) = (0usize, 100_000_000usize);
            while jump != 0 {
                loop {
                    k += jump;
                    let st = seed.len() + k * k.saturating_sub(1) / 2;
                    if st > pos {
                        break;
                    }
                }
                k -= jump;
                jump >>= 1;
            }
            k
        };

        pos = (2 * k - 1) - (pos - (seed.len() + k * (k - 1) / 2)) - 1;
    }

    seed.chars().nth(pos).unwrap()
}
