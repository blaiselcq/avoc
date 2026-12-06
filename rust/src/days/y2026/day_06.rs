use std::collections::{BTreeMap, BTreeSet};

use crate::utils::geometry::{point2, Point2};

fn load_input(input: &str) -> Vec<(usize, usize)> {
    input
        .lines()
        .filter(|line| !line.is_empty())
        .flat_map(|line| {
            let (l, rs) = line.split_once('-').unwrap();
            rs.split(',')
                .map(|r| (l.parse().unwrap(), r.parse().unwrap()))
        })
        .collect()
}

fn connections_map(connections: Vec<(usize, usize)>) -> BTreeMap<usize, BTreeSet<usize>> {
    let mut lights = BTreeMap::new();
    for (l, r) in connections {
        lights
            .entry(l)
            .and_modify(|e: &mut BTreeSet<usize>| {
                e.insert(r);
            })
            .or_insert(BTreeSet::from([r]));
        lights
            .entry(r)
            .and_modify(|e: &mut BTreeSet<usize>| {
                e.insert(l);
            })
            .or_insert(BTreeSet::from([l]));
    }
    lights
}

fn lights_with_n_connections(
    connections: &BTreeMap<usize, BTreeSet<usize>>,
    n: usize,
) -> BTreeSet<usize> {
    let keys: Vec<_> = connections.keys().cloned().collect();
    keys.iter()
        .filter_map(|k| {
            connections.get(k).and_then(|v| match v.len() < n + 1 {
                true => Some(*k),
                false => None,
            })
        })
        .collect()
}

fn get_center(connections: BTreeMap<usize, BTreeSet<usize>>) -> usize {
    let mut lights = connections;
    while lights.len() > 1 {
        let to_remove = lights_with_n_connections(&lights, 3);
        for k in &to_remove {
            lights.remove(k);
            for (_, v) in &mut lights {
                v.remove(k);
            }
        }
    }

    lights.keys().next().unwrap().clone()
}

pub fn puzzle_1(input: &str) -> String {
    get_center(connections_map(load_input(input))).to_string()
}

fn try_resolve(
    grid: &BTreeMap<usize, Point2<i32>>,
    grid_inv: &BTreeMap<Point2<i32>, usize>,
    connections: &BTreeSet<usize>,
) -> Option<Point2<i32>> {
    let candidates = [
        Point2::unit_x(),
        -Point2::unit_x(),
        Point2::unit_y(),
        -Point2::unit_y(),
    ];
    let res = connections
        .iter()
        .filter(|c| grid.contains_key(c))
        .map(|c| {
            let point = grid.get(c).unwrap().clone();
            candidates
                .iter()
                .map(|candidate| point + *candidate)
                .filter(|p| !grid_inv.contains_key(p))
                .collect::<BTreeSet<_>>()
        })
        .reduce(|acc, e| acc.intersection(&e).cloned().collect());

    match res {
        Some(list) => match list.len() {
            1 => list.first().copied(),
            _ => None,
        },
        None => None,
    }
}

pub fn puzzle_2(input: &str) -> String {
    let mut lights = connections_map(load_input(input));
    let center = get_center(lights.clone());
    let mut grid = BTreeMap::new();
    let mut grid_inv = BTreeMap::new();

    // 1. place all borders lights
    // A border light is connected to two other border lights
    let mut borders = lights_with_n_connections(&lights, 3);
    let corners = lights_with_n_connections(&lights, 2);
    let mut current = *(lights_with_n_connections(&lights, 2).first().unwrap());
    let mut direction = Point2::unit_x();
    borders.remove(&current);
    grid.insert(current, point2!(0, 0));
    grid_inv.insert(point2!(0, 0), current);
    while !borders.is_empty() {
        for c in lights.get(&current).unwrap().clone() {
            if !borders.contains(&c) || grid.contains_key(&c) {
                continue;
            }

            let current_pos = grid.get(&current).unwrap().clone();
            grid.insert(c, current_pos + direction);
            grid_inv.insert(current_pos + direction, c);

            lights.remove(&current);
            current = c;
            borders.remove(&current);
            if corners.contains(&current) {
                direction = direction.rotate();
            }
            break;
        }
    }
    lights.remove(&current);

    // 2. Fill in the rest. They must be placed inside the border
    while !lights.is_empty() {
        let keys: Vec<_> = lights.keys().cloned().collect();
        for &current in &keys {
            if let Some(pos) = try_resolve(&grid, &grid_inv, lights.get(&current).unwrap()) {
                grid.insert(current, pos);
                grid_inv.insert(pos, current);
                lights.remove(&current);
            }
        }
    }

    // 3. Transform
    let offset = point2!(47, 30) - grid.get(&1).unwrap().clone();
    for (_, v) in &mut grid {
        *v += offset;
    }

    while (*grid.get(&2).unwrap() != point2!(28, 59) && *grid.get(&3).unwrap() != point2!(56, 35)) {
        for (_, v) in &mut grid {
            let vec = *v - point2!(47, 30);
            let vec = vec.rotate();
            *v = point2!(47, 30) + vec;
        }
    }

    // Missing flips, not needed for my inputs

    let res = grid.get(&2026).unwrap();
    format!("{},{}", res.x, res.y)
}

#[cfg(test)]
mod tests {

    const INPUT: &str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    use super::*;

    #[test]
    fn test_puzzle_1() {
        assert_eq!(puzzle_1(INPUT), "6");
    }
}
