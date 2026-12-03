use std::collections::BTreeSet;

use crate::utils::geometry::{point2, Point2};

fn load_input(input: &str) -> BTreeSet<Point2<i32>> {
    input
        .lines()
        .filter(|line| !line.is_empty())
        .enumerate()
        .flat_map(|(lin, l)| {
            l.chars().enumerate().filter_map(move |(col, c)| match c {
                '#' => Some(point2!(lin as i32, col as i32)),
                _ => None,
            })
        })
        .collect()
}

pub fn puzzle_1(input: &str) -> String {
    let input = load_input(input);
    let mut count = 0;
    for tree_left in &input {
        let candidates_lin = input
            .iter()
            .filter(|p| p.x == tree_left.x && p.y > tree_left.y);
        for tree_right in candidates_lin {
            let size = tree_right.y - tree_left.y;
            if input.contains(&(*tree_right + point2!(size, 0)))
                && input.contains(&(*tree_left + point2!(size, 0)))
            {
                count += 1;
            }
        }
    }
    count.to_string()
}

pub fn puzzle_2(input: &str) -> String {
    let input = load_input(input);
    let mut count = 0;
    for tree_left in &input {
        let candidates_lin = input
            .iter()
            .filter(|p| p.x >= tree_left.x && p.y > tree_left.y);
        for tree_right in candidates_lin {
            let dy = tree_right.y - tree_left.y;
            let dx = tree_right.x - tree_left.x;
            if input.contains(&(*tree_right + point2!(dy, -dx)))
                && input.contains(&(*tree_left + point2!(dy, -dx)))
            {
                count += 1;
            }
        }
    }
    count.to_string()
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_load_input() {
        let map = "#...#
.....
.....
.....
#..##";
        let map = load_input(map);
        assert_eq!(
            map,
            BTreeSet::from([
                point2!(0, 0),
                point2!(0, 4),
                point2!(4, 0),
                point2!(4, 3),
                point2!(4, 4)
            ])
        );
    }

    #[test]
    fn test_puzzle_1() {
        let map = "#...#
.....
.....
.....
#...#";
        assert_eq!(puzzle_1(map), "1");
        let map = ".##..
.##.#
.....
#.##.
..##.";
        assert_eq!(puzzle_1(map), "2");
        let map = "#####
#####
#####
#####
#####";
        assert_eq!(puzzle_1(map), "30");
    }

    #[test]
    fn test_puzzle_2() {
        let map = "#...#
.....
.....
.....
#...#";
        assert_eq!(puzzle_2(map), "1");
        let map = ".#...
....#
.....
#....
...#.";
        assert_eq!(puzzle_2(map), "1");
        let map = "#.###
.##.#
##.##
.#.#.
.##.#";
        assert_eq!(puzzle_2(map), "5");
        let map = "#######
#######
#######
#######
#######
#######
#######";
        assert_eq!(puzzle_2(map), "196");
    }
}
