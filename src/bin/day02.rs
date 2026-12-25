fn main() {
    let program = std::fs::read_to_string("day02.txt")
        .expect("no day02.txt")
        .trim()
        .to_string();

    let mut current = 0;
    let mut distance = 0;
    let mut freq = [0i32; 6];
    for next in program.chars().map(index_of) {
        let step = (next - current).rem_euclid(6);
        distance += if step == 0 { 6 } else { step };

        current = next;
        freq[current as usize] += 1;
    }
    println!("{distance}");

    current = 0;
    distance = 0;
    for _ in 0..=program.len() {
        for next_del in (1..=6).rev() {
            let next = (current + next_del) % 6;
            if freq[next as usize] > 0 {
                freq[next as usize] -= 1;
                distance += next_del;
                current = next;
                break;
            }
        }
    }
    println!("{distance}");
}

fn index_of(c: char) -> i32 {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("unknown color: {c}"),
    }
}
