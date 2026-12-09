use std::{
    collections::{HashMap, HashSet},
    fs,
};

pub fn result_a() {
    let res = a();
    println!("{},{}", res[0], res[1]);
}

pub fn result_b() {
    let res = b();
    println!("{},{}", res[0], res[1]);
}

fn a() -> [i32; 2] {
    let input = fs::read_to_string("src/inputs/day7").expect("Couldn't read input file");
    let rows: Vec<_> = input.split('\n').filter(|s| !s.is_empty()).collect();
    let mut coordinates: HashMap<String, [i32; 2]> = HashMap::new();
    let mut instructions: HashMap<String, String> = HashMap::new();
    let mut references: HashMap<String, HashSet<String>> = HashMap::new();

    parse_input(&rows, &mut instructions, &mut references);
    return read_coords(
        "SHOVEL".to_string(),
        &mut coordinates,
        &instructions,
        &references,
        &mut HashSet::new(),
    );
}

fn read_coords(
    start: String,
    coordinates: &mut HashMap<String, [i32; 2]>,
    instructions: &HashMap<String, String>,
    references: &HashMap<String, HashSet<String>>,
    visited: &mut HashSet<String>,
) -> [i32; 2] {
    if coordinates.contains_key(&start) {
        //println!("just had the coords for {}", start);
        return *coordinates.get(&start).unwrap();
    }
    if visited.contains(&start) {
        return [-1, -1];
    }
    visited.insert(start.to_owned());

    //println!("start: {}", start);

    references
        .get(&start)
        .unwrap_or(&HashSet::new())
        .iter()
        .for_each(|r| {
            let coords = read_coords(r.clone(), coordinates, instructions, references, visited);
            if coords != [-1, -1] {
                coordinates.insert(r.clone(), coords);
            }
        });

    //println!("found references for: {}", start);
    visited.remove(&start);
    return execute(instructions.get(&start).unwrap(), coordinates);
}

fn execute(instruction: &String, coordinates: &HashMap<String, [i32; 2]>) -> [i32; 2] {
    //println!("{}", instruction);
    if instruction.contains("at ") {
        let coords = instruction.split("at ").collect::<Vec<_>>()[1];
        let co: Vec<_> = coords.split(",").collect();
        let c0: i32 = co[0].parse().unwrap();
        let c1: i32 = co[1].parse().unwrap();
        return [c0, c1];
    }
    if instruction.contains("from ") {
        let inst: Vec<_> = instruction.split(" from ").collect();
        let delta = inst[0];
        let co: Vec<_> = delta.split(",").collect();
        let c0: i32 = co[0].parse().unwrap();
        let c1: i32 = co[1].parse().unwrap();
        let origin = coordinates.get(inst[1]).unwrap();
        return [origin[0] + c0, origin[1] + c1];
    }
    if instruction.contains("to ") {
        let inst: Vec<_> = instruction.split("to ").collect();
        let delta = inst[0];
        let co: Vec<_> = delta.split(",").collect();
        let c0: i32 = co[0].parse().unwrap();
        let c1: i32 = co[1].parse().unwrap();
        let origin = coordinates.get(inst[1]).unwrap();
        return [origin[0] - c0, origin[1] - c1];
    }
    if instruction.contains("between ") {
        let inst = instruction.split("between ").collect::<Vec<_>>()[1];
        let points: Vec<[i32; 2]> = inst
            .split(" and ")
            .map(|s| s.to_string())
            .map(|c| *coordinates.get(&c).unwrap())
            .collect();
        return [
            (points[0][0] + points[1][0]) / 2,
            (points[0][1] + points[1][1]) / 2,
        ];
    }
    if instruction.contains("from ") {
        let inst: Vec<_> = instruction.split(" from ").collect();
        let delta = inst[0];
        let co: Vec<_> = delta.split(",").collect();
        let c0: i32 = co[0].parse().unwrap();
        let c1: i32 = co[1].parse().unwrap();
        let origin = coordinates.get(inst[1]).unwrap();
        return [origin[0] + c0, origin[1] + c1];
    }
    if instruction.contains("after") {
        let inst = instruction.split("after ").collect::<Vec<_>>()[1];
        let points: Vec<[i32; 2]> = inst
            .split(" and ")
            .map(|s| s.to_string())
            .map(|c| *coordinates.get(&c).unwrap())
            .collect();
        let delta = [points[1][0] - points[0][0], points[1][1] - points[0][1]];
        return [(points[1][0] + delta[0]), (points[1][1] + delta[1])];
    }
    //println!("{}", instruction);
    panic!("Instructions unclear")
}

fn parse_input(
    rows: &Vec<&str>,
    instructions: &mut HashMap<String, String>,
    references: &mut HashMap<String, HashSet<String>>,
) {
    for row in rows {
        let lr: Vec<_> = row.split(" is ").collect();
        //println!("lr[0]: {}", lr[0]);
        //println!("lr[1]: {}", lr[1]);
        let left = lr[0].to_string();
        let instruction = lr[1].to_string();
        let mut ref_set: HashSet<String> = HashSet::new();
        references
            .get(&left)
            .unwrap_or(&HashSet::new())
            .iter()
            .for_each(|r| {
                ref_set.insert(r.to_string());
            });
        let found_references = find_references(&instruction);
        found_references.iter().for_each(|r| {
            ref_set.insert(r.to_string());
        });
        if left == "FKPF" {
            //println!("left: {}, instruction: {}", left, instruction);
        }
        instructions.insert(left.clone(), instruction.clone());
        references.insert(left.clone(), ref_set);
    }
}

fn find_references(instruction: &String) -> HashSet<String> {
    let mut output = HashSet::new();
    if instruction.contains("at") {
    } else if instruction.contains("from") {
        let other = instruction.split(" from ").collect::<Vec<_>>()[1];
        output.insert(other.to_string());
    } else if instruction.contains("between") {
        let inst = instruction.split("between ").collect::<Vec<_>>()[1];
        inst.split(" and ").map(|s| s.to_string()).for_each(|s| {
            output.insert(s);
        });
    }
    return output;
}

fn b() -> [i32; 2] {
    let input = fs::read_to_string("src/inputs/day7").expect("Couldn't read input file");
    let rows: Vec<_> = input.split('\n').filter(|s| !s.is_empty()).collect();
    let mut coordinates: HashMap<String, [i32; 2]> = HashMap::new();
    let mut references: Vec<Vec<String>> = Vec::new();

    for i in 0..rows.len() {
        references.push(get_points(rows[i]));
    }

    let mut j = 1;
    //while coordinates.get("X").is_none() {
    for _ in 0..8 {
        for i in 0..rows.len() {
            //println!("i: {}", i);
            let unknown: Vec<_> = references
                .get(i)
                .unwrap()
                .iter()
                .filter(|r| !coordinates.contains_key(*r))
                .collect();
            if unknown.len() > 0 {
                let mut us = "".to_string();
                unknown.iter().for_each(|u| {
                    us.push_str(u);
                    us.push_str(", ");
                });
                let mut rs = "".to_string();
                references.get(i).unwrap().iter().for_each(|r| {
                    rs.push_str(r);
                    rs.push_str(", ");
                });
                //println!("references: {}", rs);
            }
            if unknown.len() == 1 {
                let coords = get_coordinates(rows[i], &coordinates, references[i].clone());
                coordinates.insert(unknown[0].clone(), coords);
                if *unknown[0] == "X".to_string() {
                    break;
                }
                //println!("I know {} now!", unknown[0]);
            }
        }
        /*println!(
            "found {} coordinates (out of {}) in {} loops",
            coordinates.len(),
            rows.len(),
            j
        );*/
        j += 1;
    }

    return *coordinates.get("X").unwrap();
}

fn get_coordinates(
    line: &str,
    coordinates: &HashMap<String, [i32; 2]>,
    references: Vec<String>,
) -> [i32; 2] {
    if line.contains("at ") {
        let coords = line.split("at ").collect::<Vec<_>>()[1];
        let co: Vec<_> = coords.split(",").collect();
        let c0: i32 = co[0].parse().unwrap();
        let c1: i32 = co[1].parse().unwrap();
        return [c0, c1];
    }
    if line.contains("between") {
        let p1 = references[0].clone();
        let p2 = references[1].clone();
        let p3 = references[2].clone();
        if coordinates.get(&p1).is_none() {
            let p2c = coordinates.get(&p2).unwrap();
            let p3c = coordinates.get(&p3).unwrap();
            return [(p2c[0] + p3c[0]) / 2, (p2c[1] + p3c[1]) / 2];
        } else if coordinates.get(&p2).is_none() {
            let p1c = coordinates.get(&p1).unwrap();
            let p3c = coordinates.get(&p3).unwrap();
            return [p1c[0] + p1c[0] - p3c[0], p1c[1] + p1c[1] - p3c[1]];
        } else if coordinates.get(&p3).is_none() {
            let p1c = coordinates.get(&p1).unwrap();
            let p2c = coordinates.get(&p2).unwrap();
            return [p1c[0] + p1c[0] - p2c[0], p1c[1] + p1c[1] - p2c[1]];
        }
        panic!("somehow none of the coordinates is empty");
    }
    if line.contains("from") {
        let p1 = references[0].clone();
        let p2 = references[1].clone();
        let s_line: Vec<_> = line.split(" is ").collect();
        let ss_line: Vec<_> = s_line[1].split(" from ").collect();
        let sss_line: Vec<_> = ss_line[0].split(",").collect();
        let d0: i32 = sss_line[0].parse().unwrap();
        let d1: i32 = sss_line[1].parse().unwrap();

        if coordinates.get(&p1).is_none() {
            let p2c = coordinates.get(&p2).unwrap();
            return [p2c[0] + d0, p2c[1] + d1];
        } else if coordinates.get(&p2).is_none() {
            let p1c = coordinates.get(&p1).unwrap();
            return [p1c[0] - d0, p1c[1] - d1];
        }
        panic!("somehow both coordinates are known");
    }
    panic!("There are no coordinates for you!");
}

fn get_points(line: &str) -> Vec<String> {
    let split_line: Vec<&str> = line.split(" is ").collect();
    let p1 = split_line[0].to_string();
    let right = split_line[1];
    if right.contains("at ") {
        return vec![p1];
    }
    if right.contains("between") {
        let inst = right.split("between ").collect::<Vec<_>>()[1];
        let points: Vec<String> = inst.split(" and ").map(|s| s.to_string()).collect();
        return vec![p1, points[0].clone(), points[1].clone()];
    }
    if right.contains("from") {
        let p2 = right.split(" from ").collect::<Vec<_>>()[1].to_string();
        return vec![p1, p2];
    }
    panic!("You shouldn't be here");
}

fn parse_inv(
    rows: &[&str],
    instructions: &mut HashMap<String, String>,
    references: &mut HashMap<String, HashSet<String>>,
) {
    for row in rows {
        let lr: Vec<_> = row.split(" is ").collect();
        //println!("lr[0]: {}", lr[0]);
        //println!("lr[1]: {}", lr[1]);
        let left = lr[0].to_string();
        let instruction = lr[1].to_string();
        let found_references = find_references(&instruction);
        for fr in found_references.iter() {
            let mut ref_set: HashSet<String> = HashSet::new();
            references
                .get(fr)
                .unwrap_or(&HashSet::new())
                .iter()
                .for_each(|r| {
                    ref_set.insert(r.to_string());
                });
            found_references.iter().for_each(|r| {
                ref_set.insert(r.to_string());
            });
            ref_set.remove(fr);
            ref_set.insert(left.clone());
            if found_references.len() == 2 {
                let other = found_references.iter().filter(|r| *r != fr).last().unwrap();
                let inst = "after ".to_string() + other + " and " + left.as_str();
                instructions.insert(fr.clone(), inst.clone());
                if fr == "FKPF" {
                    /*println!(
                        "left: {}, instruction: {}, other: {}, inst: {}",
                        left, instruction, fr, inst
                    );*/
                }
            } else if found_references.len() == 1 {
                let inst = instruction
                    .replace("from", "to")
                    .replace(found_references.iter().last().unwrap(), left.as_str());
                if fr == "FKPF" {
                    /*println!(
                        "left: {}, instruction: {}, other: {}, inst: {}",
                        left, instruction, fr, inst
                    );*/
                }
                instructions.insert(found_references.iter().last().unwrap().clone(), inst);
            }
            references.insert(fr.clone(), ref_set);
        }
    }
}

/*fn parse_inv(
    rows: &Vec<&str>,
    inv_instructions: &mut HashMap<String, String>,
    inv_refs: &mut HashMap<String, HashSet<String>>,
    instructions: &HashMap<String, String>,
    references: &HashMap<String, HashSet<String>>,
) {
    for row in rows {
        let lr: Vec<_> = row.split(" is ").collect();
        //println!("lr[0]: {}", lr[0]);
        //println!("lr[1]: {}", lr[1]);
        let left = lr[0].to_string();
        let instruction = lr[1].to_string();
        let found_references = find_references(&instruction);
        for fr in found_references.iter() {
            if instructions.contains_key(fr) {
                continue;
            }
            let mut ref_set: HashSet<String> = HashSet::new();
            references
                .get(&left)
                .unwrap_or(&HashSet::new())
                .iter()
                .for_each(|r| {
                    ref_set.insert(r.to_string());
                });
            found_references.iter().for_each(|r| {
                ref_set.insert(r.to_string());
            });
            ref_set.remove(fr);
            ref_set.insert(left.clone());
            if found_references.len() == 2 {
                let other = found_references.iter().filter(|r| *r != fr).last().unwrap();
                let inst = "after ".to_string() + other + " and " + left.as_str();
                inv_instructions.insert(fr.clone(), inst.clone());
                if fr == "FKPF" {
                    println!(
                        "left: {}, instruction: {}, other: {}, inst: {}",
                        left, instruction, fr, inst
                    );
                }
            } else if found_references.len() == 1 {
                let inst = instruction
                    .replace("from", "to")
                    .replace(found_references.iter().last().unwrap(), left.as_str());
                if fr == "FKPF" {
                    println!(
                        "left: {}, instruction: {}, other: {}, inst: {}",
                        left, instruction, fr, inst
                    );
                }
                inv_instructions.insert(found_references.iter().last().unwrap().clone(), inst);
            }
            inv_refs.insert(fr.clone(), ref_set);
        }
    }
}*/
