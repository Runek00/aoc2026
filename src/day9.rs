use crate::tools::{
    Point,
    Side::{self, D, L, R, U},
    dirs, get_dir, read_tab,
};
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
    //println!("{}", res);
}

fn a() -> usize {
    let input = fs::read_to_string("src/inputs/day9").expect("Couldn't read input file");
    let mut tab = read_tab(input);
    let mut changes = 1;
    while changes > 0 {
        changes = 0;
        for row in 0..tab.len() {
            for col in 0..tab[0].len() {
                if tab[row][col] != '.' {
                    continue;
                }
                let point = Point {
                    r: row.try_into().unwrap(),
                    c: col.try_into().unwrap(),
                };
                if check_known(point.clone(), &tab) {
                    tab[row][col] = find_known(point, &tab);
                    changes += 1;
                }
            }
        }
    }
    /*for row in 0..tab.len() {
        let mut row_str = "".to_string();
        tab[row].iter().for_each(|c| row_str.push(*c));
        println!("{}", row_str);
    }*/
    return calculate_cost(tab);
}

fn b() -> usize {
    3
}

fn calculate_cost(tab: Vec<Vec<char>>) -> usize {
    let mut output = 0;
    for row in 0..tab.len() {
        for col in 0..tab[0].len() {
            output += match tab[row][col] {
                '|' => 2,
                '-' => 3,
                'F' => 5,
                '7' => 7,
                'L' => 11,
                'J' => 13,
                _ => 0,
            } * (1 + row + 1000 * col);
        }
    }
    return output;
}

fn check_connection(side: Side, point: Point, tab: &Vec<Vec<char>>) -> Option<bool> {
    let checked = point.clone() + get_dir(&side);
    let checked_char = checked.from(&tab);
    if checked_char.is_none() {
        return Some(false);
    }
    let cc = checked_char.unwrap();
    if cc == '.' {
        return None;
    }
    if cc == '#' {
        return Some(false);
    }
    let connected_if_up = ['|', 'F', '7'];
    let connected_if_down = ['|', 'J', 'L'];
    let connected_if_left = ['-', 'F', 'L'];
    let connected_if_right = ['-', 'J', '7'];

    return match side {
        U => Some(connected_if_up.contains(&cc)),
        L => Some(connected_if_left.contains(&cc)),
        R => Some(connected_if_right.contains(&cc)),
        D => Some(connected_if_down.contains(&cc)),
    };
}

fn check_known(point: Point, tab: &Vec<Vec<char>>) -> bool {
    let mut t_count = 0;
    let mut f_count = 0;
    for d in dirs() {
        let cc = check_connection(d, point.clone(), &tab);
        if cc.is_none() {
            continue;
        }
        if cc.unwrap() {
            t_count += 1;
        } else {
            f_count += 1;
        }
    }
    return t_count == 2 || f_count == 2;
}

fn find_known(point: Point, tab: &Vec<Vec<char>>) -> char {
    let down_connected = ['|', 'F', '7'];
    let up_connected = ['|', 'J', 'L'];
    let right_connected = ['-', 'F', 'L'];
    let left_connected = ['-', 'J', '7'];
    let mut solution_set: HashSet<char> = HashSet::new();
    ['|', '-', 'F', '7', 'J', 'L'].iter().for_each(|e| {
        solution_set.insert(*e);
    });

    for s in dirs() {
        let cc = check_connection(s, point.clone(), &tab);
        if cc.is_none() {
            continue;
        }
        solution_set = solution_set
            .iter()
            .filter(|e| {
                if cc.unwrap() {
                    return match s {
                        L => left_connected.contains(e),
                        R => right_connected.contains(e),
                        U => up_connected.contains(e),
                        D => down_connected.contains(e),
                    };
                } else {
                    return match s {
                        L => !left_connected.contains(e),
                        R => !right_connected.contains(e),
                        U => !up_connected.contains(e),
                        D => !down_connected.contains(e),
                    };
                }
            })
            .map(|e| e.to_owned())
            .collect();
    }
    return *solution_set.iter().last().unwrap();
}
