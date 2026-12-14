

use std::{
    io::{self, Read},
};


fn main() {
    let mut input = String::new();
    io::stdin()
        .read_to_string(&mut input)
        .expect("error while reading stdin");

    let (seed, start, length) = parse_input(&input);
   
    
    println!("part 1: {}", get_password(&seed, start, length));
    let fuckme = 100000000000000;
    println!("part 2: {}", get_password(&seed, start+fuckme, length));
}

fn parse_input(input: &str) -> (&str, usize, usize) {
    let lines: Vec<Vec<&str>> = input
        .lines()
        .map(|line| line.split_whitespace().collect())
        .collect();

    (lines[0][1], lines[1][2].parse().unwrap(), lines[2][2].parse().unwrap())
}

// getthe smallest n such that length would be
// big enough to contain pos after the nth step
fn get_range(pos: usize, mut length: usize) -> usize {
    let mut n = 0;
    while length < pos {
        n += 1;
        length += n;
    }
    
    n
}


fn get_index(pos: usize, slen: usize) -> usize {
    if pos <= slen {
        return pos;
    }

    let n = get_range(pos, slen);
    let prevlen = slen + n*(n-1)/2; // length before the nth step
    let offset = pos - prevlen;
    get_index(2*n - offset, slen)
}


fn get_password(seed: &str, start: usize, length: usize) -> String {

    let mut s = String::new();
    let slen = seed.len();
    for i in start..(start+length) {
        let pos = get_index(i, slen);
        let c: char = seed.as_bytes()[pos-1] as char;
        s.push(c);
    }

    s
}
