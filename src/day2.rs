use crate::tools::freq_map_str;
use std::collections::HashMap;
use std::fs;

pub fn result_a() {
    println!("{}", a());
}

pub fn result_b() {
    println!("{}", b());
}

fn a() -> usize {
    let path = "src/inputs/day2";
    let input = fs::read_to_string(path).expect("Can't read the file");
    return dist_counter(input);
}

fn b() -> usize {
    let path = "src/inputs/day2";
    let input = fs::read_to_string(path).expect("Can't read the file");
    let order = ['r', 'v', 'b', 'g', 'y', 'o'];
    let dist_map = dist_map(['r', 'o', 'y', 'g', 'b', 'v']);
    let freq_map = freq_map_str(input);
    let mut prev = 'r';
    let mut dist = 0;
    for c in order {
        if freq_map.get(&c).is_none() || freq_map.get(&c).unwrap() == &0 {
            continue;
        }

        let mut dist_key = String::from("");
        dist_key.push(prev);
        dist_key.push(c);
        dist += dist_map.get(&dist_key).unwrap();

        dist += 6 * (freq_map.get(&c).unwrap() - 1);
        prev = c;
    }
    return dist;
}

fn dist_counter(input: String) -> usize {
    let order = ['r', 'o', 'y', 'g', 'b', 'v'];
    let dist_map = dist_map(order);
    let mut prev = 'r';
    let mut dist = 0;
    for c in input.chars() {
        if c.is_whitespace() {
            break;
        }
        let mut key = String::from("");
        key.push(prev);
        key.push(c);
        //println!("key: {}", key);
        dist += dist_map.get(&key).unwrap();
        prev = c.clone();
    }
    dist
}

fn dist_map(order: [char; 6]) -> HashMap<String, usize> {
    let mut dist_map: HashMap<String, usize> = HashMap::new();
    for i in 0..6 {
        for j in 0..6 {
            let key = key_name(order, i, j);
            let val = if i >= j { 6 - (i - j) } else { j - i };
            dist_map.insert(key, val);
        }
    }
    dist_map
}

fn key_name(order: [char; 6], i: usize, j: usize) -> String {
    let mut key = String::from("");
    //println!("i: {}, j: {}", i, j);
    key.push(order[i]);
    key.push(order[j]);
    key
}
