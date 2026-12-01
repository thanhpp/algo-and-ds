use std::collections::{BinaryHeap, HashMap};

fn main() {
    println!(
        "{:?}",
        count_most_freq_frac(&[1, 2, 3, 4, 0], &[2, 3, 6, 8, 4])
    )
}

fn count_most_freq_frac(x_arr: &[usize], y_arr: &[usize]) -> ((usize, usize), usize) {
    let mut max_x = BinaryHeap::<usize>::new();
    let mut max_y = BinaryHeap::<usize>::new();

    let mut map_x = HashMap::<usize, usize>::new();
    let mut map_y = HashMap::<usize, usize>::new();

    for x in x_arr {
        match map_x.get_mut(x) {
            None => {
                map_x.insert(*x, 1);
                max_x.push(*x);
            }
            Some(c) => {
                *c += 1;
            }
        }
    }

    for y in y_arr {
        match map_y.get_mut(y) {
            None => {
                map_y.insert(*y, 1);
                max_y.push(*y);
            }
            Some(c) => {
                *c += 1;
            }
        }
    }

    let (uniq_x, uniq_y) = (
        map_x.keys().cloned().collect::<Vec<usize>>(),
        map_y.keys().cloned().collect::<Vec<usize>>(),
    );

    for x in uniq_x {
        if x < 1 {
            continue;
        }
        let mut mul = 1;
        loop {
            mul += 1;

            let tmp = x * mul;
            let should_break = match max_x.peek() {
                None => true,
                Some(&v) => v < tmp,
            };
            if should_break {
                break;
            }

            let c1 = match map_x.get(&tmp) {
                None => {
                    continue;
                }
                Some(c1) => *c1,
            };

            if let Some(c) = map_x.get_mut(&x) {
                *c += c1;
            }

            if should_break {
                break;
            }

            // map_x.remove(&tmp);
        }
    }

    for y in uniq_y {
        if y < 1 {
            continue;
        }

        let mut mul = 1;
        loop {
            mul += 1;

            let tmp = y * mul;
            let should_break = match max_y.peek() {
                None => true,
                Some(&v) => v < tmp,
            };
            if should_break {
                break;
            }

            let c1 = match map_y.get(&tmp) {
                None => {
                    continue;
                }
                Some(c1) => *c1,
            };

            if let Some(c) = map_y.get_mut(&y) {
                *c += c1;
            }
            // map_y.remove(&tmp);

            mul += 1;
        }
    }

    println!("map_x: {:?}", map_x);
    println!("map_y: {:?}", map_y);

    let (mut res_x, mut res_y) = (1, 1);
    let mut res_count = 0;

    for (x, c_x) in map_x.iter() {
        for (y, c_y) in map_y.iter() {
            let count = *c_x.min(c_y);
            if count <= res_count {
                continue;
            }
            res_x = *x;
            res_y = *y;
            res_count = count;
        }
    }

    ((res_x, res_y), res_count)
}
