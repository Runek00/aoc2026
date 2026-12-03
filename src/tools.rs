use std::{collections::HashMap, hash::Hash};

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
