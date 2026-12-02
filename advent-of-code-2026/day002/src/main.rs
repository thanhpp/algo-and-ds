use std::{collections::HashMap, fs::File, io::Read};

fn main() {
    solve1();
    solve2();
}

fn solve1() {
    let mut path = String::new();
    File::open("input-path.txt")
        .unwrap()
        .read_to_string(&mut path)
        .unwrap();

    let mut input1 = String::new();
    File::open("input-1.txt")
        .unwrap()
        .read_to_string(&mut input1)
        .unwrap();

    let path: Vec<char> = path.chars().collect();

    let mut cur_idx = 0;
    let mut total_walk = 0;
    for step in input1.chars() {
        let mut walk = 0;
        loop {
            cur_idx += 1;
            walk += 1;
            if cur_idx >= path.len() {
                cur_idx = 0
            }
            if path[cur_idx] == step {
                break;
            }
        }
        total_walk += walk;
    }

    println!("solve1: {}", total_walk);
}

fn solve2() {
    let mut path = String::new();
    File::open("input-path.txt")
        .unwrap()
        .read_to_string(&mut path)
        .unwrap();

    let mut input1 = String::new();
    File::open("input-1.txt")
        .unwrap()
        .read_to_string(&mut input1)
        .unwrap();

    let mut hmap = HashMap::<char, isize>::new();
    for c in input1.chars() {
        hmap.entry(c).and_modify(|v| *v += 1).or_insert(1);
    }

    let mut sorted = String::new();
    match hmap.get(&'r') {
        None => {}
        Some(v) => {
            sorted += &vec!['r'; *v as usize].iter().copied().collect::<String>();
        }
    }
    for c in ['o', 'y', 'g', 'b', 'v'].iter().rev() {
        match hmap.get(c) {
            None => continue,
            Some(v) => {
                sorted += &vec![c; *v as usize].iter().copied().collect::<String>();
            }
        }
    }

    println!("sorted: {}", sorted);

    let path: Vec<char> = path.chars().collect();

    let mut cur_idx = 0;
    let mut total_walk = 0;
    for step in sorted.chars() {
        let mut walk = 0;
        loop {
            cur_idx += 1;
            walk += 1;
            if cur_idx >= path.len() {
                cur_idx = 0
            }
            if path[cur_idx] == step {
                break;
            }
        }
        total_walk += walk;
    }

    println!("solve2: {}", total_walk);
}

// fn c_to_index(c: &char) -> usize {
//     let RED_INDEX = 0;
//     let ORANGE_INDEX = 1;
//     let YELLOW_INDEX = 2;
//     let GREEN_INDEX = 3;
//     let BLUE_INDEX = 4;
//     let VIOLET_INDEX = 5;

//     match c {
//         'r' => RED_INDEX,
//         'o' => ORANGE_INDEX,
//         'y' => YELLOW_INDEX,
//         'g' => GREEN_INDEX,
//         'b' => BLUE_INDEX,
//         'v' => VIOLET_INDEX,
//         _ => 1,
//     }
// }
