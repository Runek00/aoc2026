use std::{
    collections::{HashMap, HashSet},
    fs,
};

pub fn result_a() {
    println!("{}", a());
}

pub fn result_b() {
    let res = b();
    println!("{},{}", res[0], res[1]);
}

fn a() -> usize {
    let str = fs::read_to_string("src/inputs/day6").expect("Couldn't read input file");
    let connections = map_connections(str);
    let side = connections.len().isqrt();
    let hside = side / 2;
    let midpoints = find_midpoints(&connections, hside);
    return find_middle(&connections, midpoints, hside);
}

fn find_middle(
    connections: &HashMap<usize, HashSet<usize>>,
    midpoints: HashSet<usize>,
    hside: usize,
) -> usize {
    let mut cand: HashSet<usize> = HashSet::new();
    for midpoint in midpoints {
        let mut visited: HashSet<usize> = HashSet::new();
        let candidates = dfs_inside(connections, hside, midpoint, &mut visited);
        if cand.is_empty() {
            cand = candidates;
        } else {
            cand = cand
                .intersection(&candidates)
                .map(|c| c.to_owned())
                .collect();
        }
    }
    if cand.len() != 1 {
        let mut cands: String = "".to_string();
        cand.iter().for_each(|c| {
            cands.push_str(c.to_string().as_str());
            cands.push_str(", ");
        });
    }
    return *cand.iter().last().unwrap();
}

fn dfs_inside(
    connections: &HashMap<usize, HashSet<usize>>,
    limit: usize,
    point: usize,
    visited: &mut HashSet<usize>,
) -> HashSet<usize> {
    if visited.contains(&point) {
        return HashSet::new();
    }
    let neighbours = connections.get(&point).unwrap();
    if neighbours.len() < 3 {
        visited.insert(point);
        return HashSet::new();
    }
    let mut output: HashSet<usize> = HashSet::new();
    if limit == 0 {
        output.insert(point);
        visited.insert(point);
        return output;
    }
    if neighbours.len() == 3 {
        let mut the_good_one: &usize = &0;
        for neighbour in neighbours {
            if connections.get(neighbour).unwrap().len() != 4 {
                visited.insert(*neighbour);
                continue;
            }
            the_good_one = neighbour;
        }
        visited.insert(point);
        output = output
            .union(&dfs_inside(connections, limit - 1, *the_good_one, visited))
            .map(|p| p.to_owned())
            .collect();
    } else if neighbours.len() == 4 {
        let mut the_good_one: &usize = &0;
        'nloop: for neighbour in neighbours {
            for nn in connections.get(neighbour).unwrap() {
                if visited.contains(nn) {
                    visited.insert(*neighbour);
                    continue 'nloop;
                }
            }
            the_good_one = neighbour;
        }
        visited.insert(point);
        output = output
            .union(&dfs_inside(connections, limit - 1, *the_good_one, visited))
            .map(|p| p.to_owned())
            .collect();
    }
    return output;
}

fn find_midpoints(connections: &HashMap<usize, HashSet<usize>>, hside: usize) -> HashSet<usize> {
    let corners: Vec<usize> = connections
        .iter()
        .filter(|(_, v)| {
            return v.len() == 2;
        })
        .map(|(k, _)| k.clone())
        .collect();

    let mut midpoints: HashSet<usize> = HashSet::new();
    for corner in corners {
        let mut visited: HashSet<usize> = HashSet::new();
        let points = dfs_on_sides(connections, hside, corner, &mut visited).unwrap();
        midpoints.insert(points[0]);
        midpoints.insert(points[1]);
    }
    let mut midstr: String = "".to_string();
    midpoints.iter().for_each(|m| {
        midstr.push_str(m.to_string().as_str());
        midstr.push_str(", ");
    });
    return midpoints;
}

fn dfs_on_sides(
    connections: &HashMap<usize, HashSet<usize>>,
    limit: usize,
    start: usize,
    visited: &mut HashSet<usize>,
) -> Option<Vec<usize>> {
    if visited.contains(&start) {
        return None;
    }
    visited.insert(start);
    let neighbours = connections.get(&start).unwrap();
    if neighbours.len() > 3 || neighbours.len() < 2 {
        return None;
    }
    if limit == 0 {
        return Some(vec![start]);
    }
    let mut output: Vec<usize> = Vec::new();
    if neighbours.len() == 2 {
        for neighbour in neighbours {
            output.push(dfs_on_sides(connections, limit - 1, *neighbour, visited).unwrap()[0]);
        }
    } else if neighbours.len() == 3 {
        for neighbour in neighbours {
            let possible = dfs_on_sides(connections, limit - 1, *neighbour, visited);
            if possible.is_none() {
                continue;
            }
            output.push(possible.unwrap()[0]);
        }
    }
    return Some(output);
}

fn map_connections(str: String) -> HashMap<usize, HashSet<usize>> {
    let mut connections: HashMap<usize, HashSet<usize>> = HashMap::new();
    str.split("\n").filter(|s| !s.is_empty()).for_each(|s| {
        let by_dash: Vec<String> = s.split("-").map(|s| s.to_string()).collect();
        let left: usize = by_dash[0].parse().unwrap();
        by_dash[1]
            .split(",")
            .filter(|s| !s.is_empty())
            .for_each(|s| {
                let right: usize = s.parse().unwrap();
                let mut left_set: HashSet<usize> = HashSet::new();
                connections
                    .get(&left)
                    .unwrap_or(&HashSet::new())
                    .iter()
                    .for_each(|r| {
                        left_set.insert(*r);
                    });
                left_set.insert(right);
                connections.insert(left, left_set);
                let mut right_set: HashSet<usize> = HashSet::new();
                connections
                    .get(&right)
                    .unwrap_or(&HashSet::new())
                    .iter()
                    .for_each(|l| {
                        right_set.insert(*l);
                    });
                right_set.insert(left);
                connections.insert(right, right_set);
            });
    });
    connections
}

fn b() -> [usize; 2] {
    let str = fs::read_to_string("src/inputs/day6").expect("Couldn't read input file");
    let connections = map_connections(str);
    let side = connections.len().isqrt();
    let mut coords: HashMap<usize, [usize; 2]> = HashMap::new();
    let mut tab: Vec<Vec<usize>> = Vec::new();
    for _ in 0..side {
        tab.push(Vec::new());
    }
    build_tab(connections, &mut tab, &mut coords);
    /*for i in 0..side {
        let mut s: String = "".to_string();
        for j in 0..tab[i].len() {
            s.push_str(tab[i][j].to_string().as_str());
            s.push_str(", ");
        }
        println!("{}", s);
    }*/

    let mut c1 = *coords.get(&1).unwrap();
    let mut c2 = *coords.get(&2).unwrap();
    let mut c3 = *coords.get(&3).unwrap();
    let mut c2026 = *coords.get(&2026).unwrap();
    let mut i = 0;

    while !check_123_relative_pos(c1, c2, c3) {
        c1 = rot90(c1, side);
        c2 = rot90(c2, side);
        c3 = rot90(c3, side);
        c2026 = rot90(c2026, side);
        i += 1;
        if i == 4 {
            break;
        }
    }
    c1 = [c1[1], c1[0]];
    c2 = [c2[1], c2[0]];
    c3 = [c3[1], c3[0]];
    c2026 = [c2026[1], c2026[0]];
    let mut i = 0;

    while !check_123_relative_pos(c1, c2, c3) {
        c1 = rot90(c1, side);
        c2 = rot90(c2, side);
        c3 = rot90(c3, side);
        c2026 = rot90(c2026, side);
        i += 1;
        if i == 4 {
            break;
        }
    }
    let drow = 47 - c1[0];
    let dcol = 30 - c1[1];
    return [c2026[0] + drow, c2026[1] + dcol];
}

fn check_123_relative_pos(c1: [usize; 2], c2: [usize; 2], c3: [usize; 2]) -> bool {
    let rot_done = c1[0] > c2[0]
        && c1[0] - c2[0] == 47 - 29
        && c1[1] < c2[1]
        && c2[1] - c1[1] == 59 - 30
        && c3[0] > c1[0]
        && c3[0] - c1[0] == 56 - 47;
    rot_done
}

fn rot90(point: [usize; 2], size: usize) -> [usize; 2] {
    return [size - point[1] - 1, point[0]];
}

fn build_tab(
    connections: HashMap<usize, HashSet<usize>>,
    tab: &mut [Vec<usize>],
    coords: &mut HashMap<usize, [usize; 2]>,
) {
    let corners: HashSet<usize> = connections
        .iter()
        .filter(|(_, v)| {
            return v.len() == 2;
        })
        .map(|(k, _)| k.clone())
        .collect();

    let cor0 = *corners.iter().last().unwrap();
    let mut row = 0;
    let mut start = cor0;
    fill_border(start, &connections, tab, coords, row, 0);
    row += 1;
    start = get_next_start(start, &connections, coords);
    while !corners.contains(&start) {
        fill_inside(start, &connections, tab, coords, row, 0);
        row += 1;
        start = get_next_start(start, &connections, coords);
    }
    fill_border(start, &connections, tab, coords, row, 0);
}

fn fill_inside(
    start: usize,
    connections: &HashMap<usize, HashSet<usize>>,
    tab: &mut [Vec<usize>],
    coords: &mut HashMap<usize, [usize; 2]>,
    row: usize,
    col: usize,
) {
    tab[row].push(start);
    coords.insert(start, [row, col]);
    let neighbours = connections.get(&start).unwrap();
    if neighbours.len() == 3 {
        let visited_count = neighbours
            .iter()
            .filter(|n| {
                let key_set: HashSet<usize> = coords.keys().map(|k| k.to_owned()).collect();
                return key_set.contains(n);
            })
            .count();
        if visited_count == 1 {
            let next = get_next_inside(start, connections, coords);
            fill_inside(next, connections, tab, coords, row, col + 1);
        } else {
            return;
        }
    } else if neighbours.len() == 4 {
        let next = get_next_inside(start, connections, coords);
        fill_inside(next, connections, tab, coords, row, col + 1);
    }
}

fn get_next_inside(
    current: usize,
    connections: &HashMap<usize, HashSet<usize>>,
    coords: &mut HashMap<usize, [usize; 2]>,
) -> usize {
    let neighbours = connections.get(&current).unwrap();
    return *neighbours
        .iter()
        .filter(|n| {
            return connections.get(n).unwrap().len() >= 3;
        })
        .filter(|n| {
            let key_set: HashSet<usize> = coords.keys().map(|k| k.to_owned()).collect();
            return !key_set.contains(n);
        })
        .filter(|n| {
            return connections
                .get(n)
                .unwrap()
                .iter()
                .filter(|nn| {
                    let key_set: HashSet<usize> = coords.keys().map(|k| k.to_owned()).collect();
                    return key_set.contains(nn);
                })
                .count()
                == 2;
        })
        .last()
        .unwrap();
}

fn fill_border(
    start: usize,
    connections: &HashMap<usize, HashSet<usize>>,
    tab: &mut [Vec<usize>],
    coords: &mut HashMap<usize, [usize; 2]>,
    row: usize,
    col: usize,
) {
    tab[row].push(start);
    coords.insert(start, [row, col]);
    let neighbours = connections.get(&start).unwrap();
    if neighbours.len() == 2 {
        let visited_count = neighbours
            .iter()
            .filter(|n| {
                let key_set: HashSet<usize> = coords.keys().map(|k| k.to_owned()).collect();
                return key_set.contains(n);
            })
            .count();
        if visited_count == 0 {
            let next = get_next_start(start, connections, coords);
            fill_border(next, connections, tab, coords, row, col + 1);
        } else {
            return;
        }
    } else if neighbours.len() == 3 {
        let next = get_next_start(start, connections, coords);
        fill_border(next, connections, tab, coords, row, col + 1);
    }
}

fn get_next_start(
    current: usize,
    connections: &HashMap<usize, HashSet<usize>>,
    coords: &mut HashMap<usize, [usize; 2]>,
) -> usize {
    let neighbours = connections.get(&current).unwrap();
    return *neighbours
        .iter()
        .filter(|n| {
            return connections.get(n).unwrap().len() < 4;
        })
        .filter(|n| {
            let key_set: HashSet<usize> = coords.keys().map(|k| k.to_owned()).collect();
            return !key_set.contains(n);
        })
        .last()
        .unwrap();
}
