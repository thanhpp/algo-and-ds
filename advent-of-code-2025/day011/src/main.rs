use std::collections::{HashMap, HashSet};

fn main() {
    let input = include_str!("../input.0.1");
    let edges = read(input);

    println!("p1 {}", p1(&edges));

    println!("p2 {}", p2(&edges));
}

#[derive(Clone, Debug)]
pub struct Edge {
    pub from: String,
    pub to: Vec<String>,
}

impl Edge {
    fn from(s: &str) -> Self {
        let (s0, s1) = s.split_once(": ").unwrap();
        Self {
            from: s0.to_string(),
            to: s1.split(' ').map(|ss| ss.to_string()).collect(),
        }
    }
}

fn read(input: &str) -> Vec<Edge> {
    input.lines().map(Edge::from).collect()
}

fn p1(edges: &[Edge]) -> usize {
    let mut edges_map: HashMap<String, Vec<String>> = HashMap::new();
    for e in edges.iter() {
        edges_map.insert(e.from.clone(), e.to.clone());
    }

    println!("map {:?}", edges_map);

    let mut count = 0;
    let mut visited = HashSet::new();

    dfs(&edges_map, &mut visited, "you", "out", &mut count);

    count
}

fn dfs(
    edges_map: &HashMap<String, Vec<String>>,
    visited: &mut HashSet<String>,
    next_vertex: &str,
    target: &str,
    count: &mut usize,
) {
    if visited.contains(next_vertex) {
        return;
    }

    if next_vertex.eq(target) {
        *count += 1;
        return;
    }

    visited.insert(next_vertex.to_string());
    match edges_map.get(next_vertex) {
        None => {}
        Some(next_vertexes) => {
            for v in next_vertexes.iter() {
                dfs(edges_map, visited, v, target, count);
            }
        }
    }

    visited.remove(next_vertex);
}

fn p2(edges: &[Edge]) -> usize {
    let mut edges_map: HashMap<String, Vec<String>> = HashMap::new();
    for e in edges.iter() {
        edges_map.insert(e.from.clone(), e.to.clone());
    }

    let mut count = 0;
    let mut visited = HashSet::new();
    let mut path = Vec::new();
    let mut invalid = HashSet::new();

    dfs_2(
        &edges_map,
        &mut visited,
        &mut invalid,
        "svr",
        &mut count,
        false,
        false,
        &mut path,
    );

    count
}

fn dfs_2(
    edges_map: &HashMap<String, Vec<String>>,
    visited: &mut HashSet<String>,
    invalid: &mut HashSet<String>,
    next_vertex: &str,
    count: &mut usize,
    found_fft: bool,
    found_dac: bool,
    path: &mut Vec<String>,
) {
    if visited.contains(next_vertex) {
        return;
    }
    if found_fft && invalid.contains(next_vertex) {
        return;
    }
    // println!("visiting {}", next_vertex);

    if next_vertex.eq("out") {
        if found_fft && found_dac {
            *count += 1;
        }
        // println!("found out {:?} {} {}", path, found_fft, found_dac);
        return;
    }

    // no need to find
    if next_vertex.eq("dac") && !found_fft {
        return;
    }

    let old_count = *count;
    visited.insert(next_vertex.to_string());
    path.push(next_vertex.to_string());
    match edges_map.get(next_vertex) {
        None => {}
        Some(next_vertexes) => {
            for v in next_vertexes.iter() {
                dfs_2(
                    edges_map,
                    visited,
                    invalid,
                    v,
                    count,
                    v.eq("fft") || found_fft,
                    v.eq("dac") || found_dac,
                    path,
                );
            }
        }
    }

    if found_fft && old_count == *count {
        invalid.insert(next_vertex.to_string());
    }
    visited.remove(next_vertex);
    path.pop();
}

// fn p2_2(edges: &[Edge]) -> usize {
//     let mut edges_map: HashMap<String, Vec<String>> = HashMap::new();
//     for e in edges.iter() {
//         edges_map.insert(e.from.clone(), e.to.clone());
//     }

//     println!("map {:?}", edges_map);

//     let mut count = 0;
//     let mut visited = HashSet::new();
//     dfs(&edges_map, &mut visited, "svr", "fft", &mut count);
//     visited.clear();

//     let mut count_2 = 0;
//     dfs(&edges_map, &mut visited, "fft", "dac", &mut count_2);
//     visited.clear();

//     let mut count_3 = 0;
//     dfs(&edges_map, &mut visited, "dac", "out", &mut count_3);
//     visited.clear();

//     println!("{} {} {}", count, count_2, count_3);

//     count * count_2 * count_3
// }
