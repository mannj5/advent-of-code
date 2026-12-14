
use std::{
    collections::HashMap,
    io::{self, Read},
};

type Pt = (i64, i64);

#[derive(Debug, Clone)]
enum Rule<'a> {
    At(Pt),
    Offset { from: &'a str, dist: Pt },
    Between(&'a str, &'a str),
}


fn main() {
    let mut input = String::new();
    io::stdin()
        .read_to_string(&mut input)
        .expect("failed to read stdin");

    let rules = parse_input(&input);
    let mut memo = HashMap::new();
    match part1("SHOVEL", &rules, &mut memo) {
        Some((x, y)) => println!("part 1: {x},{y}"),
        None => println!("something went wrong."),
    }
}

fn parse_pos(s: &str) -> Pt {
    let (a, b) = s.split_once(',').expect("expected x,y");
    (a.parse().unwrap(), b.parse().unwrap())
}


fn parse_input(input: &str) -> HashMap<&str, Rule<'_>> {

    input.lines()
    .map(|line| {
        let w: Vec<&str> = line.split_whitespace().collect();

        let rule = match w[2] {
            "at" => Rule::At(parse_pos(w[3])),
            "between" => Rule::Between(w[3], w[5]),
            _ => Rule::Offset { from: w[4], dist: parse_pos(w[2]) },
        };
        (w[0], rule)
    })
    .collect()

}

fn part1<'a>(
    name: &'a str,
    rules: &HashMap<&'a str, Rule<'a>>,
    memo: &mut HashMap<&'a str, Option<Pt>>
) -> Option<Pt> {

    if let Some(&v) = memo.get(name) {
        return v;
    }

    let p = match rules.get(name)? {
        Rule::At(p) => Some(*p),
        Rule::Offset { from, dist } => {
            part1(from, rules, memo).map(|(x, y)| (x + dist.0, y + dist.1))
        },
        Rule::Between(a, b) => {
            let (ax, ay) = part1(a, rules, memo).unwrap();
            let (bx, by) = part1(b, rules, memo).unwrap();
            Some(((ax + bx) / 2, (ay + by) / 2))
        }
    };

    if name == "C" {
        let Some((x, y)) = p else { todo!() };
        println!("part 2: {x},{y}");
    }
    memo.insert(name, p);
    p
}
