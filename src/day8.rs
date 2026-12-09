use std::{
    collections::{HashMap, HashSet},
    fs,
};

pub fn result_a() {
    let res = a();
    println!("{}", res);
}

pub fn result_b() {
    let res = b();
    println!("{}", res);
}

fn a() -> String {
    let input = fs::read_to_string("src/inputs/day8").expect("Couldn't read input file");
    let rows: Vec<_> = input.split("\n").filter(|r| !r.is_empty()).collect();
    let seed = rows[0].split(": ").collect::<Vec<_>>()[1];
    let start: usize = rows[1].split(": ").collect::<Vec<_>>()[1].parse().unwrap();
    let length: usize = rows[2].split(": ").collect::<Vec<_>>()[1].parse().unwrap();
    let mut ppww = seed.to_string();
    let mut step = 0;
    while ppww.len() < start + length {
        extend_step(&mut ppww, step);
        step += 1;
    }
    return ppww[start - 1..start - 1 + length].to_string();
}

fn extend_step(seed: &mut String, step: usize) {
    if step * 2 >= seed.len() {
        panic!("seed too short");
    }
    for i in 0..step + 1 {
        seed.push(seed.chars().nth(step * 2 - i).unwrap())
    }
}

fn b() -> String {
    let input = fs::read_to_string("src/inputs/test8").expect("Couldn't read input file");
    let rows: Vec<_> = input.split("\n").filter(|r| !r.is_empty()).collect();
    //let seed = rows[0].split(": ").collect::<Vec<_>>()[1];
    let seed = "ab";
    let s: u64 = rows[1].split(": ").collect::<Vec<_>>()[1].parse().unwrap();
    let start = 1000/*00000000000*/ + s;
    let mut i = 1;
    let mut ss = 0;
    while ss < start {
        ss += i;
        i += 1;
    }
    let length: u64 = rows[2].split(": ").collect::<Vec<_>>()[1].parse().unwrap();
    let mut ppww = seed.to_string();
    let mut step = 0;
    while ppww.len() < (start + length).try_into().unwrap() {
        extend_step(&mut ppww, step);
        step += 1;
        //println!("{}", ppww);
    }
    return ppww[(start - 1).try_into().unwrap()..(start - 1 + length).try_into().unwrap()]
        .to_string();
}
