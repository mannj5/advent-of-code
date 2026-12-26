use std::{
    io::{self, Read},
    collections::HashSet,
};

fn main() {
    let mut input = String::new();
    io::stdin()
        .read_to_string(&mut input)
        .expect("error reading from stdin");

    println!("part 1: {}", run(&input));
    println!("part 2: {}", backtrack(&input));
}

/* PART 1 */
fn run(input: &str) -> i64 {
    let lines: Vec<Vec<&str>> = input
        .lines()
        .map(|s| s.split_whitespace().skip(2).collect())
        .collect();

    let mut acc = 2026;
    for line in lines {
        if eval_predicate(&line, acc) {
            acc = eval_line(&line, acc)
        }
    }

    acc
}

/* PART 2 */
fn backtrack(input: &str) -> usize {
    let lines: Vec<Vec<&str>> = input
        .lines()
        .rev()
        .map(|s| s.split_whitespace().skip(2).collect())
        .collect();

    let mut starts = HashSet::from([2026]);
    for line in lines {
        starts = starts
            .into_iter()
            .flat_map(|x| {
                let (a, b) = undo(x, &line);
                [a, b]
            })
            .flatten()
            .collect();
    }

    starts.len()
}

fn undo(old: i64, line: &Vec<&str>) -> (Option<i64>, Option<i64>) {
    let op = if line[1] == "+" { sub } else { add };
    let new = match line[2].parse() { // num is second operand
        Ok(num) => op(old, num),
        _ => match line[0].parse() {
            Ok(num) => match line[1] {
                "+" => op(old, num),
                _ => num - old,
            },
            _ => 0,
        }
    };
    
    let mut ret = (None, None);
    if eval_predicate(line, new) {
        ret.0 = Some(new);
    }
    if !eval_predicate(line, old) {
        ret.1 = Some(old);
    }
    ret

}

fn eval_predicate(line: &Vec<&str>, acc: i64) -> bool {
    if line.len() == 3 {
        return true;
    }

    if let Ok(num) = line[6].parse() {
        if line[5] == ">" {
            return acc > num;
        }
        return acc < num;
    }
    false
}

fn add(a: i64, b: i64) -> i64 { a + b }
fn sub(a: i64, b: i64) -> i64 { a - b }

fn eval_line(line: &Vec<&str>, acc: i64) -> i64 {
    let op = if line[1] == "+" { add } else { sub };

    match line[0].parse() {
        Ok(num) => op(num, acc), // num is first operand
        _ => match line[2].parse() {
            Ok(num) => op(acc, num),
            _ => 0,
        }
    }
}
