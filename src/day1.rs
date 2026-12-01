use std::collections::HashMap;
use std::fs;

pub fn result_a() {
    a();
}

pub fn result_b() {
    b();
}

fn a() {
    let input = fs::read_to_string("src/inputs/day1").expect("Can't read the file");

    let arr = input.split("\n");
    let arr2 = arr
        .filter(|s| !s.is_empty())
        .map(|s| s.parse::<u32>().unwrap());

    let mut freq: HashMap<u32, u32> = HashMap::new();

    arr2.for_each(|n| {
        if freq.contains_key(&n) {
            let v = freq.get(&n).unwrap() + 1;
            freq.insert(n, v);
        } else {
            freq.insert(n, 1);
        }
    });

    let mut a: u32 = 0;
    let mut b: u32 = 0;
    let mut c: u32 = 0;

    let mut x: u32 = 0;
    let mut y: u32 = 0;
    let mut z: u32 = 0;

    freq.iter().for_each(|(k, v)| {
        let mut nk = *k;
        let mut nv = *v;
        if a == 0 {
            a = nk;
            x = nv;
            return;
        }
        if nv > x {
            let tk = a;
            let tv = x;
            a = nk;
            x = nv;
            nk = tk;
            nv = tv;
        }
        if b == 0 {
            b = nk;
            y = nv;
            return;
        }
        if nv > y {
            let tk = b;
            let tv = y;
            b = nk;
            y = nv;
            nk = tk;
            nv = tv;
        }
        if c == 0 {
            c = nk;
            z = nv;
            return;
        }
        if nv > z {
            c = nk;
            z = nv;
        }
    });
    println!("{}", a * b * c);
}

fn b() {
    let input = fs::read_to_string("src/inputs/day1").expect("Can't read the file");

    let arr = input.split("\n");
    let arr2 = arr
        .filter(|s| !s.is_empty())
        .map(|s| s.parse::<u32>().unwrap());

    let mut freq: HashMap<u32, u32> = HashMap::new();

    arr2.for_each(|n| {
        if freq.contains_key(&n) {
            let v = freq.get(&n).unwrap() + 1;
            freq.insert(n, v);
        } else {
            freq.insert(n, 1);
        }
    });

    let mut a: u32 = 0;
    let mut b: u32 = 0;
    let mut c: u32 = 0;

    let mut x: u32 = 112105312;
    let mut y: u32 = 112105312;
    let mut z: u32 = 112105312;

    freq.iter().for_each(|(k, v)| {
        let mut nk = *k;
        let mut nv = *v;
        if a == 0 {
            a = nk;
            x = nv;
            return;
        }
        if nv < x {
            let tk = a;
            let tv = x;
            a = nk;
            x = nv;
            nk = tk;
            nv = tv;
        }
        if b == 0 {
            b = nk;
            y = nv;
            return;
        }
        if nv < y {
            let tk = b;
            let tv = y;
            b = nk;
            y = nv;
            nk = tk;
            nv = tv;
        }
        if c == 0 {
            c = nk;
            z = nv;
            return;
        }
        if nv < z {
            c = nk;
            z = nv;
        }
    });
    println!("{}", a * b * c);
}
