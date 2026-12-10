use std::{
    collections::HashMap,
    fmt::{Display, write},
    hash::Hash,
    ops::Add,
};

use crate::tools::Side::{D, L, R, U};

pub fn freq_map_str(input: String) -> HashMap<char, usize> {
    let char_vec: Vec<char> = input.chars().collect();
    freq_map(char_vec)
}

pub fn freq_map<T>(input: Vec<T>) -> HashMap<T, usize>
where
    T: Eq,
    T: Hash,
{
    let mut freq_map: HashMap<T, usize> = HashMap::new();
    for c in input {
        let freq = freq_map.get(&c).unwrap_or(&0);
        freq_map.insert(c, freq + 1);
    }
    freq_map
}

pub fn read_tab(input: String) -> Vec<Vec<char>> {
    let lines: Vec<_> = input
        .split('\n')
        .filter(|l| l.len() > 0)
        .map(|l| {
            let line: Vec<_> = l.chars().collect();
            return line;
        })
        .collect();
    return lines;
}

#[derive(Copy, Clone)]
pub enum Side {
    L,
    R,
    U,
    D,
}

pub fn dirs() -> Vec<Side> {
    return vec![L, R, U, D];
}

pub fn get_dir(side: &Side) -> Point {
    return match side {
        L => Point { r: 0, c: -1 },
        R => Point { r: 0, c: 1 },
        U => Point { r: -1, c: 0 },
        D => Point { r: 1, c: 0 },
    };
}

#[derive(Copy, Clone, Eq, Hash, PartialEq)]
pub struct Point {
    pub r: i32,
    pub c: i32,
}

impl Point {
    pub fn from<T: Copy>(&self, tab: &Vec<Vec<T>>) -> Option<T> {
        if !self.inn(tab) {
            return None;
        }
        let r: usize = self.r.try_into().unwrap();
        let c: usize = self.c.try_into().unwrap();
        return Some(tab[r][c]);
    }

    fn inn<T>(&self, tab: &Vec<Vec<T>>) -> bool {
        if self.r < 0 || self.c < 0 {
            return false;
        }
        let r: usize = self.r.try_into().unwrap();
        let c: usize = self.c.try_into().unwrap();
        if r >= tab.len() || c >= tab[r].len() {
            return false;
        } else {
            return true;
        }
    }
}

impl Add for Point {
    type Output = Point;

    fn add(self, other: Point) -> Point {
        return Point {
            r: self.r + other.r,
            c: self.c + other.c,
        };
    }
}
