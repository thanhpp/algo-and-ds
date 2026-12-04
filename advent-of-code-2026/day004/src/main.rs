use std::{collections::HashMap, fs::File, io::Read};

fn main() {
    let raw = read("input-1.txt");
    solve1(&raw);
    solve2(&raw.concat());
    // solve1(&[raw.concat()]);
}

fn read(p: &str) -> Vec<String> {
    let mut raw = String::new();

    File::open(p).unwrap().read_to_string(&mut raw).unwrap();

    raw.lines().map(|l| l.to_string()).collect()
}

fn solve1(raw: &[String]) {
    println!("{}", raw.iter().fold(0, |acc, s| acc + solve_single(s)));
}

fn solve2(raw: &str) {
    // find a minimum
    let mut minimum_path = Vec::<char>::new();
    let raw = raw.chars().collect::<Vec<char>>();
    for c in raw.iter() {
        minimum_path.push(*c);

        if check_2(&minimum_path, &raw) {
            println!("minpath {}", minimum_path.len());
            break;
        }
    }
}

fn solve_single(s: &str) -> usize {
    let chars: Vec<char> = s.chars().collect();
    dfs(&chars, &mut vec![], 0, usize::MAX)
}

fn check(path: &[char], expect: &[char]) -> bool {
    if path.is_empty() {
        return false;
    }

    if path.len() > expect.len() {
        return false;
    }

    let repeat = expect.len() / path.len() + 1;
    let repeated = path.repeat(repeat);

    for (i, c) in expect.iter().enumerate() {
        if *c == '?' {
            continue;
        }

        if repeated[i] != *c {
            return false;
        }
    }

    true
}

fn check_2(path: &[char], expect: &[char]) -> bool {
    if path.is_empty() {
        return false;
    }

    if path.len() > expect.len() {
        return false;
    }

    let mut path = path.to_vec();

    for (i, c) in expect.iter().enumerate() {
        if *c == '?' {
            continue;
        }

        // try to write the c back to path, skip if not success
        let idx = i % path.len();
        if path[idx] != '?' && path[idx] != *c {
            return false;
        }
        path[idx] = *c;
        let repeat = expect.len() / path.len() + 1;
        let repeated = path.repeat(repeat);

        if repeated[i] != *c {
            return false;
        }
    }

    true
}

fn dfs(expect: &[char], path: &mut Vec<char>, index: usize, min_val: usize) -> usize {
    // println!("dfs path:{:?}", path);
    // path too long, don't need to try
    if path.len() >= min_val {
        return min_val;
    }

    if check(path, expect) {
        return path.len();
    }

    let mut this_min_val = min_val;
    match expect[index] {
        '?' => {
            for try_c in ['r', 'o', 'y', 'g', 'b', 'v'] {
                path.push(try_c);
                let v = dfs(expect, path, index + 1, this_min_val);
                this_min_val = this_min_val.min(v);
                path.pop();
            }
        }
        _ => {
            path.push(expect[index]);
            let v = dfs(expect, path, index + 1, this_min_val);
            this_min_val = this_min_val.min(v);
            path.pop();
        }
    }

    this_min_val.min(min_val)
}

fn dfs_2(
    expect: &[char],
    path: &mut Vec<char>,
    res: &mut HashMap<usize, Vec<Vec<char>>>,
    index: usize,
    min_val: usize,
) -> usize {
    // println!("dfs path:{:?}", path);
    // path too long, don't need to try
    if path.len() >= min_val {
        return min_val;
    }

    // println!("checking {:?}", path);
    if check(path, expect) {
        match res.get_mut(&path.len()) {
            None => {
                res.insert(path.len(), vec![path.clone()]);
            }
            Some(v) => v.push(path.clone()),
        }
        return path.len();
    }

    let mut this_min_val = min_val;
    match expect[index] {
        '?' => {
            for try_c in ['r', 'o', 'y', 'g', 'b', 'v'] {
                path.push(try_c);
                let v = dfs_2(expect, path, res, index + 1, this_min_val);
                this_min_val = this_min_val.min(v);
                path.pop();
            }
        }
        _ => {
            path.push(expect[index]);
            let v = dfs_2(expect, path, res, index + 1, this_min_val);
            this_min_val = this_min_val.min(v);
            path.pop();
        }
    }

    this_min_val
}
