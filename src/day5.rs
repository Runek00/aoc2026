use std::collections::HashSet;
use std::fs;

pub fn result_a() {
    println!("{}", a());
}

pub fn result_b() {
    println!("{}", b());
}

fn a() -> usize {
    let str = fs::read_to_string("src/inputs/day5").expect("Couldn't read input file");
    let buttons: HashSet<String> = str
        .replace("\n", "")
        .split(" ")
        .filter(|s| !s.is_empty())
        .map(|s| s.trim_prefix("[").trim_suffix("]"))
        .map(|s| s.to_string())
        .collect();
    let mut results: HashSet<usize> = HashSet::new();
    results.insert(0);
    for button in buttons.iter() {
        let disp = selector(button, 0);
        if disp == 0 {
            continue;
        }
        results.insert(disp.clone());
        for button2 in buttons.iter() {
            let disp2 = selector(button2, disp);
            if disp2 == 0 {
                continue;
            }
            results.insert(disp2.clone());
            for button3 in buttons.iter() {
                let disp3 = selector(button3, disp2);
                results.insert(disp3.clone());
            }
        }
    }
    return results.iter().sum();
}

fn b() -> usize {
    let str = fs::read_to_string("src/inputs/day5").expect("Couldn't read input file");
    let buttons: HashSet<String> = str
        .replace("\n", "")
        .split(" ")
        .filter(|s| !s.is_empty())
        .map(|s| s.trim_prefix("[").trim_suffix("]"))
        .map(|s| s.to_string())
        .collect();
    let mut results: HashSet<usize> = HashSet::new();
    traverse(buttons, 0, &mut results);
    return results.iter().sum();
}

fn traverse(buttons: HashSet<String>, disp: usize, results: &mut HashSet<usize>) {
    if disp > 9999 {
        return;
    }
    if results.contains(&disp) {
        return;
    }
    results.insert(disp.clone());
    for button in buttons.iter() {
        let d2 = selector(button, disp);
        if d2 == 0 {
            continue;
        }
        traverse(buttons.clone(), d2, results);
    }
}

fn selector(button: &String, disp: usize) -> usize {
    if button == "oct" {
        return oct(disp);
    }
    if button == "bksp" {
        return bksp(disp);
    }
    if button.starts_with("*") {
        let num: usize = button.replace("*", "").parse().unwrap();
        return multi(disp, num);
    }
    if button.starts_with("/") {
        let num: usize = button.replace("/", "").parse().unwrap();
        return div(disp, num);
    }
    if button.contains("->") {
        let nums: Vec<_> = button
            .split("->")
            .map(|s| {
                let out: usize = s.parse().unwrap();
                return out;
            })
            .collect();
        return num_to_num(disp, nums[0], nums[1]);
    }
    return digit(disp, button.parse().unwrap());
}

fn digit(disp: usize, num: usize) -> usize {
    if disp == 0 {
        return num;
    }
    return disp * 10 + num;
}

fn multi(disp: usize, num: usize) -> usize {
    return disp * num;
}

fn div(disp: usize, num: usize) -> usize {
    return disp / num;
}

fn num_to_num(disp: usize, from: usize, to: usize) -> usize {
    return disp
        .to_string()
        .replace(&from.to_string(), &to.to_string().as_str())
        .parse()
        .unwrap();
}

fn oct(disp: usize) -> usize {
    let mut d2: usize = disp;
    let mut i: u32 = 0;
    let mut result: usize = 0;
    let ten: usize = 10;
    while d2 > 0 {
        result += (d2 % 8) * ten.pow(i);
        i += 1;
        d2 /= 8;
    }
    return result;
}

fn bksp(disp: usize) -> usize {
    return disp / 10;
}
