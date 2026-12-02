use std::{
    cmp::Ordering::{Equal, Greater, Less},
    collections::BTreeMap,
};

fn load_input(input: &str) -> Vec<u32> {
    input
        .chars()
        .filter(|c| c.is_ascii_alphabetic())
        .map(|c| match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!(),
        })
        .collect()
}

fn advance(pos: &mut u32, i: u32) {
    let d = *pos % 6;
    match i.cmp(&d) {
        Less => *pos += 6 - (d - i),
        Equal => *pos += 6,
        Greater => *pos += i - d,
    }
}

pub fn puzzle_1(input: &str) -> String {
    let input = load_input(input);
    let mut pos: u32 = 0;
    for i in input {
        advance(&mut pos, i);
    }
    pos.to_string()
}

pub fn puzzle_2(input: &str) -> String {
    let input = load_input(input);
    let mut counts = BTreeMap::<u32, u32>::new();
    for i in input.iter() {
        counts.entry(*i).and_modify(|c| *c += 1).or_insert(1);
    }
    let mut pos: u32 = 0;
    while !counts.is_empty() {
        let d = pos % 6;
        let mut best = d;
        loop {
            if counts.contains_key(&best) {
                counts.entry(best).and_modify(|e| *e = *e - 1);
                if counts.get(&best).unwrap() < &1 {
                    counts.remove(&best);
                }
                advance(&mut pos, best);
                break;
            }
            if best == 0 {
                best = 5;
            } else {
                best = best - 1;
            }
        }
    }
    pos.to_string()
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_puzzle_1() {
        assert_eq!(puzzle_1("obbvb"), "16");
        assert_eq!(puzzle_1("roygbv"), "11");
        assert_eq!(puzzle_1("vbgyor"), "30");
        assert_eq!(puzzle_1("vvvvvv"), "35");
    }

    #[test]
    fn test_puzzle_2() {
        assert_eq!(puzzle_2("rybryb"), "32");
        assert_eq!(puzzle_2("vrvbvg"), "33");
        assert_eq!(puzzle_2("groovyyoyo"), "55");
        assert_eq!(puzzle_2("roygbvroygbvroygbv"), "103");
    }
}
