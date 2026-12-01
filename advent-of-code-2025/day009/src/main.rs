use std::collections::{BinaryHeap, HashMap, HashSet};

mod p2;

fn main() {
    let input = include_str!("../input.0");
    let points = read(input);
    println!("points {}", points.len());

    println!("solve_1 {}", solve_1(&points));

    println!("solve_2 {}", solve_2(&points));
}

fn read(s: &str) -> Vec<(i64, i64)> {
    s.lines()
        .map(|l| {
            let split = l.split_once(',').unwrap();
            (split.0.parse().unwrap(), split.1.parse().unwrap())
        })
        .collect()
}

fn solve_1(points: &[(i64, i64)]) -> i64 {
    let mut max_heap: BinaryHeap<Area> = BinaryHeap::new();
    for i in 0..points.len() - 1 {
        for j in i + 1..points.len() {
            max_heap.push(Area {
                a: points[i],
                b: points[j],
                v: area(&points[i], &points[j]),
            });
        }
    }

    let max_dis = max_heap.pop().unwrap();

    max_dis.v
}

fn solve_2(points: &[(i64, i64)]) -> i64 {
    let mut x_to_points = HashMap::<i64, Vec<(i64, i64)>>::new();
    let mut y_to_points = HashMap::<i64, Vec<(i64, i64)>>::new();
    for p in points.iter() {
        match x_to_points.get_mut(&p.0) {
            None => {
                x_to_points.insert(p.0, vec![*p]);
            }
            Some(v) => {
                v.push(*p);
            }
        }

        match y_to_points.get_mut(&p.1) {
            None => {
                y_to_points.insert(p.1, vec![*p]);
            }
            Some(v) => {
                v.push(*p);
            }
        }
    }

    0
}

fn area(a: &(i64, i64), b: &(i64, i64)) -> i64 {
    ((a.0 - b.0).abs() + 1) * ((a.1 - b.1).abs() + 1)
}

#[derive(Debug, PartialEq)]
pub struct Area {
    pub a: (i64, i64),
    pub b: (i64, i64),
    pub v: i64,
}

impl Eq for Area {}

impl Ord for Area {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.v.cmp(&other.v)
    }
}

impl PartialOrd for Area {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        self.v.partial_cmp(&other.v)
    }
}
