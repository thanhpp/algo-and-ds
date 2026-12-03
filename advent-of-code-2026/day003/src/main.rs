use itertools::Itertools;
use std::{
    cmp::Ordering::Equal,
    collections::{HashMap, HashSet},
    fs::File,
    io::Read,
};

fn main() {
    let parsed = read("input-1.txt");
    solve1(&parsed);
    solve2(&parsed);
}

fn read(p: &str) -> Vec<Vec<char>> {
    let mut raw = String::new();
    File::open(p).unwrap().read_to_string(&mut raw).unwrap();

    raw.lines().map(|l| l.chars().collect()).collect()
}

fn solve1(data: &[Vec<char>]) {
    // collect all # pos
    let mut pos = Vec::<(isize, isize)>::new();
    for r in 0..data.len() {
        for c in 0..data[r].len() {
            if data[r][c] != '#' {
                continue;
            }

            pos.push((r as isize, c as isize));
        }
    }

    let hset = HashSet::<(isize, isize)>::from_iter(pos.clone());

    // start from each #
    let mut count = 0;
    for (i, &(cur_r, cur_c)) in pos.iter().enumerate() {
        for j in i + 1..pos.len() {
            let (next_r, next_c) = pos[j];
            // moving to another line
            if next_r > cur_r {
                break;
            }

            // because it is a square, so we can find another point by math
            let dist = next_c - cur_c;
            let (p1, p2) = ((cur_r + dist, cur_c), (next_r + dist, next_c));

            if hset.contains(&p1) && hset.contains(&p2) {
                count += 1;
            }
        }
    }

    println!("solve1: {}", count)
}

fn solve2(data: &[Vec<char>]) {
    // collect all # pos
    let mut pos = Vec::<(isize, isize)>::new();
    for r in 0..data.len() {
        for c in 0..data[r].len() {
            if data[r][c] != '#' {
                continue;
            }

            pos.push((r as isize, c as isize));
        }
    }

    let mut dist: Vec<HashMap<isize, Vec<(isize, isize)>>> = Vec::new(); // dist^2 -> points
    for (i, p1) in pos.iter().enumerate() {
        let mut hmap = HashMap::new();
        for j in 0..pos.len() {
            if i == j {
                continue;
            }

            let d = calc_dist(p1, &pos[j]);
            match hmap.get_mut(&d) {
                None => {
                    hmap.insert(d, vec![pos[j]]);
                }
                Some(v) => {
                    v.push(pos[j]);
                }
            }
        }
        // println!("{:?}", hmap);
        dist.push(hmap);
    }

    let mut count = 0;
    let mut counted = HashSet::<Square>::new();
    // pick a point
    for (i, p1) in pos.iter().enumerate() {
        let dist_from_p1 = &dist[i];
        // println!("p1 {:?}", p1);
        for dist_pow_2 in dist_from_p1.keys().sorted() {
            let points = dist_from_p1.get(dist_pow_2).unwrap();
            if points.len() < 2 {
                continue;
            }
            // println!("dist_pow_2 {}", dist_pow_2);

            // check if 2*dist^2 <=> sqrt(2)*dist exist
            if !dist_from_p1.contains_key(&(2 * dist_pow_2)) {
                continue;
            }
            let dist_pow_2_mul_2_p1 = dist_from_p1.get(&(2 * dist_pow_2)).unwrap();

            // pick every 2 points in dist_2
            for p_2_3 in points.iter().combinations(2) {
                let (p2, p3) = (p_2_3[0], p_2_3[1]);
                // println!("raw - p2:{:?} p3:{:?}", p2, p3);

                if calc_dist(p2, p3) != 2 * dist_pow_2 {
                    continue;
                }
                // println!("p2:{:?} p3:{:?}", p2, p3);

                for p4 in dist_pow_2_mul_2_p1 {
                    if calc_dist(p2, p4) == calc_dist(p3, p4) && calc_dist(p2, p4) == *dist_pow_2 {
                        let square = Square::new(p1, p2, p3, p4);
                        if counted.contains(&square) {
                            continue;
                        }
                        // println!("p4:{:?}", p4);
                        // println!("found {:?}", square);
                        counted.insert(square);
                        count += 1;
                        continue;
                    }
                }
            }
        }
    }

    println!("solve2 {}", count)
}

fn calc_dist(p1: &(isize, isize), p2: &(isize, isize)) -> isize {
    ((p1.0 - p2.0).pow(2)) + ((p1.1 - p2.1).pow(2))
}

#[derive(Hash, PartialEq, Eq, PartialOrd, Ord, Debug)]
struct Square {
    p1: (isize, isize),
    p2: (isize, isize),
    p3: (isize, isize),
    p4: (isize, isize),
}

impl Square {
    fn new(
        p1: &(isize, isize),
        p2: &(isize, isize),
        p3: &(isize, isize),
        p4: &(isize, isize),
    ) -> Self {
        let mut v = vec![p1, p2, p3, p4];

        v.sort_by(|a, b| match a.0.cmp(&b.0) {
            Equal => a.1.cmp(&b.1),
            _ => a.0.cmp(&b.0),
        });

        Self {
            p1: *v[0],
            p2: *v[1],
            p3: *v[2],
            p4: *v[3],
        }
    }
}
