use crate::tools::{
    Point,
    Side::{self, D, L, R, U},
    dirs, get_dir, read_tab,
};
use std::{
    collections::{HashMap, HashSet, VecDeque},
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
    let input = fs::read_to_string("src/inputs/day10").expect("Couldn't read input file");
    let regions: Vec<_> = input
        .split("\n\n")
        .map(|r| read_tab(r.to_string()))
        .collect();
    let output = regions
        .iter()
        .map(|r| count_region_steps(&r))
        .reduce(|q, w| q * w)
        .unwrap();

    return output;
}

fn b() -> usize {
    3
}

fn count_region_steps(region: &Vec<Vec<char>>) -> usize {
    let mut robots: Vec<Point> = Vec::new();
    for i in 0..region.len() {
        for j in 0..region[i].len() {
            if region[i][j] == '@' {
                robots.push(Point {
                    r: i.try_into().unwrap(),
                    c: j.try_into().unwrap(),
                });
            }
        }
    }
    let output = robots
        .iter()
        .map(|r| count_robot_steps(region, r.clone()))
        .reduce(|q, w| q + w)
        .unwrap();
    return output;
}

fn count_robot_steps(region: &Vec<Vec<char>>, robot: Point) -> usize {
    struct DistPoint {
        point: Point,
        distance: usize,
    }

    let mut cur = DistPoint {
        point: robot.clone(),
        distance: 0,
    };
    let mut queue: VecDeque<DistPoint> = VecDeque::new();
    let mut visited: HashSet<Point> = HashSet::new();
    queue.push_back(cur);
    while !queue.is_empty() {
        cur = queue.pop_front().unwrap();
        if cur.point.from(region).unwrap() == '#' {
            continue;
        }
        if visited.contains(&cur.point) {
            continue;
        }
        if cur.point.from(region).unwrap() == 'S' {
            return cur.distance;
        }
        visited.insert(cur.point.clone());
        for dir in dirs() {
            let next = DistPoint {
                point: cur.point + get_dir(&dir),
                distance: cur.distance + 1,
            };
            queue.push_back(next);
        }
    }
    0
}
