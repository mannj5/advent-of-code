
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Cell {
    Damaged,
    Obstruction,
    CornerNE,
    CornerNW,
    CornerSE,
    CornerSW,
    Horizontal,
    Vertical,

}

impl Cell {
    const CONS: [Cell; 6] =
        [Cell::Horizontal, Cell::Vertical, Cell::CornerNE,
         Cell::CornerNW, Cell::CornerSE, Cell::CornerSW];
    fn from_char(c: char) -> Self {
        match c {
            '.' => Cell::Damaged,
            '#' => Cell::Obstruction,
            'L' => Cell::CornerNE,
            'J' => Cell::CornerNW,
            'F' => Cell::CornerSE,
            '7' => Cell::CornerSW,
            '-' => Cell::Horizontal,
            '|' => Cell::Vertical,
            _ => panic!("Unexpected character"),
        }
    }
}


enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    const ALL: [Direction; 4] =
        [Direction::Up, Direction::Down, Direction::Left, Direction::Right];

    fn delta(self) -> (isize, isize) {
        match self {
            Direction::Up => (0, -1),
            Direction::Down => (0, 1),
            Direction::Left => (-1, 0),
            Direction::Right => (1, 0),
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

fn calc_repair_cost(input: String) -> usize {
    let mut grid: Vec<Vec<Cell>> = input
        .lines()
        .map(|s| s.chars()
            .map(Cell::from_char)
            .collect())
        .collect();

    let mut queue = VecDeque::new();
    for (y, row) in grid.iter().enumerate() {
        for (x, &c) in row.iter().enumerate() {

            if c == Cell::Damaged {
                continue;
            }

            for dir in Direction::ALL {
                if let Some((nx, ny)) = step(&grid, (x, y), dir) {
                    if grid[ny][nx] == Cell::Damaged {
                        queue.push_back((nx, ny));
                    }
                }
            }
        }
    }

    loop {
        if let Some((x, y)) = queue.pop_front() {
            for c in Cell::CONS {
                for dir in Direction::ALL {
                    if let Some((nx, ny)) = step(&grid, (x, y), dir) {
                        let nc = grid[ny][nx];
                        if c.connects(dir) && nc.connects(dir.opposite()) {
                        } else {
                            break;
                        }
                    }
                }
            }

        } else { break; }
    }

    // go through the set of traces that were fixed and calc total
    0
}



fn step(grid: &Vec<Vec<Cell>>, (x, y): Pt, dir: Direction) -> Option<Pt> {

    let (dx, dy) = dir.delta();
    let nx = x.checked_add_signed(dx)?;
    let ny = y.checked_add_signed(dy)?;

    grid.get(ny)?.get(nx).map(|_| (nx, ny))

}

fn get_pos(pos: Pt, dir: Direction, n: usize) -> Option<Pt> {
    let (x, y) = pos;
    let (dx, dy) = dir.delta();
    if let Some(x) = x.checked_add_signed(dx) {
        if x > n-1 {
            return None
        }
        if let Some(y) = y.checked_add_signed(dy) {
            if y > n-1 {
                return None
            }
            return Some((x, y));
        }
    }
    None
}

/*
fn get_trace_type(grid: &Vec<Vec<Cell>>, p: Pt) -> Option<char> {

    let n = grid.len();
    let (y, x) = p;

    let mut cons = 0;
    let mut blks = 0;
    // 1 1 1 1
    // N S E W
    if x > 0 {
        let c = grid[y][x-1]; // WEST
        if (c == '-') || (c == 'F') || (c == 'L') {
            cons |= 0b0001;
        }
    }
    if x < n-1 {
        let c = grid[y][x+1]; // EAST
        if (c == '-') || (c == 'J') || (c == '7') {
            cons |= 0b0010;
        }
    }
    if y > 0 {
        let c = grid[y-1][x]; // SOUTH
        if (c == '|') || (c == 'F') || (c == '7') {
            cons |= 0b1000;
        }
    }
    if y < n-1 {
        let c = grid[y+1][x]; // NORTH
        if (c == '|') || (c == 'J') || (c == 'L') {
            cons |= 0b0100;
        }
    }

    println!("{y},{x} has connections {:04b}
                and blockades {:04b}\n", cons, blks);

    None


}

fn get_print_cost(p: Pt, c: char) -> u32 {
    0
}
*/
