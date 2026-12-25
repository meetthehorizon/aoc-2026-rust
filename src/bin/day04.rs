fn main() {
    let input = std::fs::read_to_string("day04.txt").expect("no day04.txt");

    let barcodes: Vec<&[u8]> = input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|x| x.as_bytes())
        .collect();
    let answer: usize = barcodes
        .iter()
        .filter_map(|&x| (1..=x.len()).find(|&p| is_period(x, p)))
        .sum();
    println!("{answer:?}");

    let barcode: Vec<u8> = input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .flat_map(|l| l.bytes())
        .collect();
    let answer: usize = (1..=barcode.len())
        .find(|&p| is_period(&barcode as &[u8], p))
        .expect("can't merge strings");
    println!("{answer:?}");
}

fn is_period(b: &[u8], p: usize) -> bool {
    for i in 0..p {
        let mut char = b'?';
        for j in (i..b.len()).step_by(p) {
            if char == b'?' {
                char = b[j];
            } else if b[j] != b'?' && char != b[j] {
                return false;
            }
        }
    }
    true
}
