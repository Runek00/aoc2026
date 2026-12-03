use crate::tools::read_tab;
use std::cmp::min;
use std::fs;

pub fn result_a() {
    println!("{}", a());
}

pub fn result_b() {
    println!("{}", b());
}

fn a() -> usize {
    let input = fs::read_to_string("src/inputs/day3").expect("Couldn't read input file");
    let tab = read_tab(input);

    let mut counter: usize = 0;

    for row in 0..tab.len() - 1 {
        let max_size = tab.len() - row;
        for col in 0..tab[0].len() - 1 {
            if tab[row][col] == '.' {
                continue;
            }
            for c2 in col + 1..min(col + max_size, tab[0].len()) {
                if tab[row][c2] == '.' {
                    continue;
                }
                let size = c2 - col;
                if tab[row + size][col] == '.' || tab[row + size][c2] == '.' {
                    continue;
                }
                counter += 1;
            }
        }
    }

    return counter;
}

fn b() -> usize {
    let input = fs::read_to_string("src/inputs/day3").expect("Couldn't read input file");
    let tab = read_tab(input);

    let mut counter: usize = 0;

    for row in 0..tab.len() - 1 {
        for col in 0..tab[0].len() - 1 {
            if tab[row][col] == '.' {
                continue;
            }
            'row: for dr in 0..tab.len() - row {
                for dc in 1..tab[0].len() - col {
                    let r2 = row + dr;
                    if r2 > tab.len() {
                        break 'row;
                    }
                    let c2 = col + dc;
                    if c2 > tab[0].len() {
                        break;
                    }
                    if tab[r2][c2] == '.' {
                        continue;
                    }
                    let r3 = r2 + dc;
                    if r3 >= tab.len() {
                        break;
                    }
                    if c2 < dr {
                        break 'row;
                    }
                    let c3 = c2 - dr;
                    if tab[r3][c3] == '.' {
                        continue;
                    }
                    let r4 = r3 - dr;
                    if c3 < dc {
                        break;
                    }
                    let c4 = c3 - dc;
                    if tab[r4][c4] == '.' {
                        continue;
                    }
                    counter += 1;
                }
            }
        }
    }
    return counter;
}
