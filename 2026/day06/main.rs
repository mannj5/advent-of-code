use std::{
    io,
    collections::{HashMap, HashSet, VecDeque},
};

type Graph = HashMap<u16, HashSet<u16>>;

fn main() {
    let g = read_and_parse();

    println!("part 1: {}", part1(&g));

}

fn read_and_parse() -> Graph {
    let mut g = Graph::new();
    let lines = io::stdin().lines();

    for line in lines {
        let line = line.unwrap();
        let (a, nodes) = line.split_once('-').expect("parsing error");
        let a: u16 = a.parse().expect("parsing error");
        
        for b in nodes.split(',') {
            let b: u16 = b.parse().expect("parsing error");
            g.entry(a).or_default().insert(b);
            g.entry(b).or_default().insert(a);
        }
    }

    g
}

fn bfs(g: &Graph, start: u16) -> HashMap<u16, u16> {
    let mut dist_map = HashMap::from([(start, 0)]);
    let mut dq = VecDeque::from([start]);

    while let Some(node) = dq.pop_front() {
        let dist = dist_map[&node];
        for &adj in &g[&node] {
            if dist_map.contains_key(&adj) {
                continue;
            }
            dq.push_back(adj);
            dist_map.insert(adj, dist + 1);
        }
    }

    dist_map
}

fn part1(g: &Graph) -> u16 {
    let corner_dists: Vec<_> = g.iter()
        .filter(|(_, ns)| ns.len() == 2)
        .map(|(&key, _)| bfs(g, key))
        .collect();

    g.keys()
        .copied()
        .min_by_key(|key| corner_dists.iter().map(|d| d[key]).max().unwrap())
        .unwrap()
}

