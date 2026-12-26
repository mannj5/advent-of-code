
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Trace {
    Damaged,
    Obstruction,
    CornerNE,
    CornerNW,
    CornerSE,
    CornerSW,
    Horizontal,
    Vertical
}

impl Trace {
    const CONS: [Trace; 6] =
        [Trace::Horizontal, Trace::Vertical, Trace::CornerNE,
         Trace::CornerNW, Trace::CornerSE, Trace::CornerSW];

    fn from_char(c: char) -> Self {
        match c {
            '.' => Trace::Damaged,
            '#' => Trace::Obstruction,
            'L' => Trace::CornerNE,
            'J' => Trace::CornerNW,
            'F' => Trace::CornerSE,
            '7' => Trace::CornerSW,
            '-' => Trace::Horizontal,
            '|' => Trace::Vertical,
            _ => panic!("Unexpected character"),
        }
    }

    #[allow(dead_code)]
    fn to_char(&self) -> char {
        match self {
            Trace::Obstruction => '#',
            Trace::Damaged => '.',
            Trace::Horizontal => '-',
            Trace::Vertical => '|',
            Trace::CornerNE => 'L',
            Trace::CornerNW => 'J',
            Trace::CornerSE => 'F',
            Trace::CornerSW => '7',
        }
    }

    fn hash(&self) -> u32 {
        match self {
            // U R D L
            // 1 2 4 8
            Trace::Damaged => 1|2|4|8,
            Trace::Obstruction => 0,
            Trace::CornerNE => 1|2,
            Trace::CornerNW => 1|8,
            Trace::CornerSE => 4|2,
            Trace::CornerSW => 4|8,
            Trace::Horizontal => 2|8,
            Trace::Vertical => 1|4,
        }
    }

    fn get_cost_at(&self, (x, y): Pt) -> u128 {
        let base = match self {
            Trace::CornerNE => 11,
            Trace::CornerNW => 13,
            Trace::CornerSE => 5,
            Trace::CornerSW => 7,
            Trace::Horizontal => 3,
            Trace::Vertical => 2,
            _ => unreachable!("no cost"),
        };
        let multiplier = 1 + y + x*1000;
        base * multiplier as u128
    }

    fn connects(&self, dir: &Direction) -> bool {
        self.hash() & dir.hash() != 0
    }
}

#[derive(Debug)]
enum Direction { Up, Down, Left, Right }

impl Direction {
    const ALL: [Direction; 4] =
        [Direction::Up, Direction::Down, Direction::Left, Direction::Right];

    fn delta(&self) -> (isize, isize) {
        match self {
            Direction::Up => (0, -1),
            Direction::Down => (0, 1),
            Direction::Left => (-1, 0),
            Direction::Right => (1, 0),
        }
    }

    fn hash(&self) -> u32 {
        match self {
            Direction::Up => 1,
            Direction::Right => 2,
            Direction::Down => 4,
            Direction::Left => 8,
        }
    }

    fn opposite(&self) -> Self {
        match self {
            Direction::Up => Direction::Down,
            Direction::Left => Direction::Right,
            Direction::Down => Direction::Up,
            Direction::Right => Direction::Left,
        }
    }
}



use std::{
    io::{self, Read},
    collections::VecDeque,
};

type Pt = (usize, usize);

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).expect("could not read from stdin");

    let cost = calc_repair_cost(input);
    println!("part 1: {}", cost);
}

fn calc_repair_cost(input: String) -> u128 {
    let mut grid: Vec<Vec<Trace>> = input
        .lines()
        .map(|s| s.chars()
            .map(Trace::from_char)
            .collect())
        .collect();

    let mut sum = 0;
    let mut queue = VecDeque::new();
    for (y, row) in grid.iter().enumerate() {
        for (x, &c) in row.iter().enumerate() {
            match c {
                Trace::Damaged => queue.push_back((x, y)),
                Trace::Obstruction => {},
                _ => sum += c.get_cost_at((x, y)),
            }
        }
    }
    
    while let Some((x, y)) = queue.pop_front() {
        if let Some(trace) = get_candidate(&grid, (x, y)) {
            grid[y][x] = trace;
            push_neighbours(&grid, &mut queue, (x, y));
            sum += trace.get_cost_at((x, y));
        }
    }

    sum
}

fn get_candidate(grid: &Vec<Vec<Trace>>, (x, y): Pt) -> Option<Trace> {
    if grid[y][x] != Trace::Damaged {
        return None;
    }

    let mut candidate = None;
    'outer: for c in Trace::CONS {
        for dir in Direction::ALL {
            let nc = match step(&grid, (x, y), &dir) {
                Some((nx, ny)) => grid[ny][nx],
                None => Trace::Obstruction,
            };

            if nc == Trace::Damaged {
                continue;
            }

            // failure condition
            if c.connects(&dir) ^ nc.connects(&dir.opposite()) {
                continue 'outer;
            }
        }

        if candidate == None {
            candidate = Some(c);
        } else {
            return None;
        }
    }

    candidate
}

#[allow(dead_code)]
fn print_grid(grid: &Vec<Vec<Trace>>) {
    for row in grid {
        let charrow: String = row.iter().map(Trace::to_char).collect();
        println!("{}", charrow);
    }
}

fn push_neighbours(grid: &Vec<Vec<Trace>>, queue: &mut VecDeque<Pt>, (x, y): Pt) {
    for dir in Direction::ALL {
        if let Some((nx, ny)) = step(&grid, (x, y), &dir) {
            if grid[ny][nx] == Trace::Damaged {
                queue.push_back((nx, ny));
            }
        }
    }
}

fn step(grid: &Vec<Vec<Trace>>, (x, y): Pt, dir: &Direction) -> Option<Pt> {
    let (dx, dy) = dir.delta();
    let nx = x.checked_add_signed(dx)?;
    let ny = y.checked_add_signed(dy)?;

    grid.get(ny)?.get(nx).map(|_| (nx, ny))
}
