use std::fs::read_to_string;

type Range = (isize, isize);

fn merge(mut a: Range, mut b: Range) -> Option<Range> {
    if a.0 > b.0 {
        (a, b) = (b, a);
    }

    if a.1 >= b.0 - 1 {
        Some((a.0, a.1.max(b.1)))
    } else {
        None
    }
}

fn intersect(mut a: Range, mut b: Range) -> Option<Range> {
    if a.0 > b.0 {
        (a, b) = (b, a)
    }

    if a.1 >= b.0 {
        Some((b.0, a.1.min(b.1)))
    } else {
        None
    }
}

fn simplify(v: &mut Vec<Range>) -> Vec<Range> {
    v.sort_unstable();
    let mut sv = Vec::<Range>::new();
    for r in v {
        if let Some(pr) = sv.last_mut() {
            if let Some(merged) = merge(*pr, *r) {
                *pr = merged;
            } else {
                sv.push(*r);
            }
        } else {
            sv.push(*r)
        }
    }
    sv
}

#[derive(Debug)]
enum Condition {
    Less(isize),
    Greater(isize),
}

impl Condition {
    pub fn parse(s: &str) -> Condition {
        let s: Vec<&str> = s.split_whitespace().collect();
        match s[1] {
            "<" => Condition::Less(s[2].parse().unwrap()),
            ">" => Condition::Greater(s[2].parse().unwrap()),
            _ => panic!("un-parsable instruction"),
        }
    }

    pub fn apply(&self, val: isize) -> bool {
        match self {
            Condition::Greater(x) => val > *x,
            Condition::Less(x) => val < *x,
        }
    }

    pub fn range_repr(&self) -> Range {
        match self {
            Condition::Less(x) => (isize::MIN, *x - 1),
            Condition::Greater(x) => (*x + 1, isize::MAX),
        }
    }

    pub fn opp_range_repr(&self) -> Range {
        match self {
            Condition::Less(x) => (*x, isize::MAX),
            Condition::Greater(x) => (isize::MIN, *x),
        }
    }
}

#[derive(Debug)]
enum Arithmetic {
    Add(isize),
    SubtractFrom(isize),
}

impl Arithmetic {
    pub fn parse(s: &str) -> Arithmetic {
        let s: Vec<&str> = s.split_whitespace().collect();
        match s[1] {
            "+" => Arithmetic::Add(s[2].parse().unwrap()),
            "-" => Arithmetic::SubtractFrom(s[0].parse().unwrap()),
            _ => panic!("un-parsable instruction"),
        }
    }

    pub fn apply(&self, val: isize) -> isize {
        match self {
            Arithmetic::Add(x) => *x + val,
            Arithmetic::SubtractFrom(x) => *x - val,
        }
    }

    pub fn reverse(&self, (l, r): Range) -> Range {
        match self {
            Arithmetic::Add(x) => (l - *x, r - *x),
            Arithmetic::SubtractFrom(x) => (*x - r, *x - l),
        }
    }
}

#[derive(Debug)]
struct Instruction {
    artihmetic: Arithmetic,
    conditional: Option<Condition>,
}

impl Instruction {
    pub fn parse(s: &str) -> Instruction {
        let s = s.split_once("= ").unwrap().1;
        if let Some((a, c)) = s.split_once(" if ") {
            Instruction {
                artihmetic: Arithmetic::parse(a),
                conditional: Some(Condition::parse(c)),
            }
        } else {
            Instruction {
                artihmetic: Arithmetic::parse(s),
                conditional: None,
            }
        }
    }

    pub fn apply(&self, val: isize) -> isize {
        if let Some(cond) = &self.conditional
            && !cond.apply(val)
        {
            return val;
        }

        self.artihmetic.apply(val)
    }

    pub fn reverse(&self, val: &Vec<Range>) -> Vec<Range> {
        let mut v: Vec<Range> = Vec::new();
        for &(l, r) in val {
            let a = self.artihmetic.reverse((l, r));

            if let Some(cond) = &self.conditional {
                if let Some(r) = intersect(a, cond.range_repr()) {
                    v.push(r);
                }
                if let Some(r) = intersect((l, r), cond.opp_range_repr()) {
                    v.push(r)
                }
            } else {
                v.push(a)
            }
        }

        simplify(&mut v)
    }
}

fn main() {
    let input = read_to_string("day11.txt").expect("no day11.txt");

    let instructions: Vec<Instruction> = input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(Instruction::parse)
        .collect();

    let mut answer = 2026;
    for i in &instructions {
        answer = i.apply(answer);
    }
    println!("{answer}");

    let mut answer: Vec<Range> = vec![(2026, 2026)];
    for i in instructions.iter().rev() {
        answer = i.reverse(&answer);
        // println!("{answer:?}")
    }

    let answer: isize = answer.iter().map(|(l, r)| r - l + 1).sum();
    println!("{answer}");
}
