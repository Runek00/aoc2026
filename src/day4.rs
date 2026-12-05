use crate::tools::read_tab;
use std::collections::{HashMap, HashSet};
use std::fs;

pub fn result_a() {
    println!("{}", a());
}

pub fn result_b() {
    println!("{}", b());
}

fn a() -> usize {
    let str = fs::read_to_string("src/inputs/day4").expect("Couldn't read input file");
    let input: Vec<_> = read_tab(str);

    return a_solution(input);
}

fn a_solution(input: Vec<Vec<char>>) -> usize {
    let mut counter: usize = 0;
    for line in input {
        let mut pos_map: HashMap<usize, char> = HashMap::new();
        let mut val_set: HashSet<char> = HashSet::new();
        for i in 0..line.len() {
            if line[i] == '?' {
                continue;
            };
            pos_map.insert(i, line[i]);
            val_set.insert(line[i]);
        }
        if val_set.len() <= 1 {
            counter += 1;
            continue;
        }
        'len_loop: for l in val_set.len()..line.len() + 1 {
            let mut cand = vec!['?'; l];
            for pos in pos_map.keys() {
                if cand[pos % l] == '?' {
                    cand[pos % l] = *pos_map.get(pos).unwrap();
                } else if cand[pos % l] != *pos_map.get(pos).unwrap() {
                    continue 'len_loop;
                }
            }
            counter += l;
            break;
        }
    }
    return counter;
}

fn b() -> usize {
    let str = fs::read_to_string("src/inputs/day4").expect("Couldn't read input file");
    let lines: String = str.replace("\n", "");
    let mut input: Vec<Vec<char>> = Vec::new();
    input.push(lines.chars().collect());

    return a_solution(input);
}
