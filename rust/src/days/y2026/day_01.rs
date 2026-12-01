use std::collections::BTreeMap;

fn load_input(input: &str) -> Vec<usize> {
    input
        .lines()
        .filter(|line| !line.is_empty())
        .map(|l| l.parse().unwrap())
        .collect()
}

pub fn puzzle_1(input: &str) -> String {
    let input = load_input(input);
    let mut counts = BTreeMap::<usize, usize>::new();
    for i in input.iter() {
        counts.entry(*i).and_modify(|c| *c += 1).or_insert(1);
    }
    let mut counts = counts.iter().collect::<Vec<_>>();
    counts.sort_by(|l, r| l.1.cmp(r.1));

    let mut sorted = counts.into_iter().rev();
    (sorted.next().unwrap().0 * sorted.next().unwrap().0 * sorted.next().unwrap().0).to_string()
}

pub fn puzzle_2(input: &str) -> String {
    let input = load_input(input);
    let mut counts = BTreeMap::<usize, usize>::new();
    for i in input.iter() {
        counts.entry(*i).and_modify(|c| *c += 1).or_insert(1);
    }
    let mut counts = counts.iter().collect::<Vec<_>>();
    counts.sort_by(|l, r| l.1.cmp(r.1));

    let mut sorted = counts.into_iter();
    (sorted.next().unwrap().0 * sorted.next().unwrap().0 * sorted.next().unwrap().0).to_string()
}

#[cfg(test)]
mod tests {

    const INPUT: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    use super::*;

    #[test]
    fn test_puzzle_1() {
        assert_eq!(puzzle_1(INPUT), "186276");
    }

    #[test]
    fn test_puzzle_2() {
        assert_eq!(puzzle_2(INPUT), "193050");
    }
}
