use std::{
    io::{self, Read},
    collections::{VecDeque, HashMap},
};

#[derive(Debug)]
struct Region {
    width: usize,
    height: usize,
    open: Vec<bool>,        // false = wall
    robots: Vec<usize>,     // the indicies of robots
    shelters: Vec<usize>,   // same but for shelters
}

impl Region {
    fn neighbours(&self, ix: usize) -> Vec<usize> {
        let (x, y) = (ix % self.width, ix / self.width);
        [
            (x > 0).then(|| ix - 1),
            (x + 1 < self.width).then(|| ix + 1),
            (y > 0).then(|| ix - self.width),
            (y + 1 < self.height).then(|| ix + self.width),
        ]
            .iter()
            .flatten()
            .copied()
            .filter(move |&n| self.open[n])
            .collect()
    }
}

fn main() {
    let mut input = String::new();
    io::stdin()
        .read_to_string(&mut input)
        .expect("could not read from stdin");

    let regions = parse(&input);
    println!("part 1: {}", calc_min_moves(&regions));
}

fn calc_min_moves(regions: &Vec<Region>) -> u128 {
    let mut total = 1;
    for region in regions {
        let mut region_total = 0;
        for (ix, _) in region.robots.iter().enumerate() {
            region_total += bfs(region, ix);
        }
        total *= region_total;
    }

    total
}

fn bfs(region: &Region, ix: usize) -> u128 {
    let cur = region.robots[ix];
    let mut dist = HashMap::from([(cur, 0)]);
    let mut queue = VecDeque::from([cur]);

    while let Some(cur) = queue.pop_front() {
        for new in region.neighbours(cur) {
            if !dist.contains_key(&new) {
                dist.insert(new, dist[&cur] + 1);
                queue.push_back(new);
            }
        }
    }

    dist[&region.shelters[ix]]
}

fn parse(input: &str) -> Vec<Region> {
    let mut regions: Vec<Region> = Vec::new();
    let lines: Vec<&str> = input.lines().map(str::trim_end).collect();
    for block in lines.split(|l| l.is_empty()) {
        regions.push(parse_region(block));
    }

    regions
}

fn parse_region(block: &[&str]) -> Region {
    let height = block.len();
    let width = block[0].len();
    let mut open = Vec::with_capacity(width * height);
    let mut robots = Vec::new();
    let mut shelters = Vec::new();

    for (y, row) in block.iter().enumerate() {
        for (x, c) in row.chars().enumerate() {
            let ix = y * width + x;
            match c {
                '.' | '#' => {},
                '@' => robots.push(ix),
                'S' => shelters.push(ix),
                _ => unreachable!(),
            }
            open.push(c != '#');
        }
    }

    Region {width, height, open, robots, shelters }
}
