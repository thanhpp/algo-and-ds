use std::{collections::HashMap, fs::File, io::Read};

fn main() {
    solve1()
}

fn solve1() {
    let mut data = String::new();
    File::open("input-1.txt")
        .unwrap()
        .read_to_string(&mut data)
        .unwrap();

    let ids: Vec<i64> = data
        .lines()
        .filter(|l| !l.is_empty())
        .map(|l| l.parse().unwrap())
        .collect();

    // println!("{:?}", ids);

    let mut hmap = HashMap::<i64, i64>::new();
    for id in ids.iter() {
        match hmap.get_mut(id) {
            None => {
                hmap.insert(*id, 1);
            }
            Some(v) => *v += 1,
        }
    }

    let mut v = hmap.into_iter().collect::<Vec<(i64, i64)>>();
    v.sort_by_key(|a| a.1);

    // println!("{:?}", v);

    println!(
        "solve 1 {}",
        v.iter().rev().take(3).map(|v| v.0).product::<i64>()
    );

    println!("solve 2 {}", v.iter().take(3).map(|v| v.0).product::<i64>());
}
