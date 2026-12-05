use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy)]
enum Button {
    None,
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace((usize, usize)),
    Octal,
    Backspace,
}

impl Button {
    fn apply(&self, number: usize) -> usize {
        let new_number = match self {
            Button::None => 0,
            Button::Append(n) => number * 10 + n,
            Button::Multiply(n) => number * n,
            Button::Divide(n) => number / n,
            Button::Replace((f, t)) => {
                if number == *f {
                    return *t;
                }
                if number == 0 {
                    return number;
                }
                let mut number = number;
                let mut res = 0;
                for n in (0..=number.ilog10()).rev() {
                    let div = 10usize.pow(n);
                    let mut digit = number / div;
                    if digit == *f {
                        digit = *t;
                    }
                    number %= div;
                    res += div * digit;
                }
                res
            }
            Button::Octal => {
                if number < 8 {
                    return number;
                }
                let mut number = number;
                let mut res = 0;
                for n in (0..=number.ilog(8)).rev() {
                    let div = 8usize.pow(n);
                    let digit = number / div;
                    res = res * 10 + digit;
                    number %= div;
                }
                res
            }
            Button::Backspace => number / 10,
        };

        if new_number > 9999 {
            return number;
        }
        new_number
    }
}

fn load_input(input: &str) -> Vec<Button> {
    input
        .trim()
        .split(' ')
        .map(|s| s.trim_matches(|c| c == ']' || c == '['))
        .map(|s| {
            if s == "0" {
                return Button::None;
            }
            if s == "oct" {
                return Button::Octal;
            }
            if s == "bksp" {
                return Button::Backspace;
            }
            if let Some(number) = s.strip_prefix('*') {
                return Button::Multiply(number.parse().unwrap());
            }
            if let Some(number) = s.strip_prefix('/') {
                return Button::Divide(number.parse().unwrap());
            }
            if s.contains("->") {
                let split = s.split_once("->").unwrap();
                return Button::Replace((split.0.parse().unwrap(), split.1.parse().unwrap()));
            }
            Button::Append(s.parse().unwrap())
        })
        .collect()
}

pub fn puzzle_1(input: &str) -> String {
    let input = load_input(input);
    let mut res = BTreeSet::from([0]);
    for _ in 0..3 {
        for r in res.clone() {
            for b in &input {
                res.insert(b.apply(r));
            }
        }
    }

    res.iter().sum::<usize>().to_string()
}

pub fn puzzle_2(input: &str) -> String {
    let input = load_input(input);
    let mut res = BTreeSet::from([0]);
    loop {
        let size = res.len();
        for r in res.clone() {
            for b in &input {
                res.insert(b.apply(r));
            }
        }
        if res.len() == size {
            break;
        }
    }

    res.iter().sum::<usize>().to_string()
}

#[cfg(test)]
mod tests {

    const INPUT: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    use super::*;

    #[test]
    fn test_operations() {
        assert_eq!(Button::None.apply(33), 0);
        assert_eq!(Button::Append(3).apply(0), 3);
        assert_eq!(Button::Append(3).apply(3), 33);
        assert_eq!(Button::Multiply(11).apply(0), 0);
        assert_eq!(Button::Multiply(11).apply(123), 1353);
        assert_eq!(Button::Divide(7).apply(118), 16);
        assert_eq!(Button::Divide(7).apply(16), 2);
        assert_eq!(Button::Replace((1, 8)).apply(101), 808);
        assert_eq!(Button::Replace((0, 8)).apply(0), 8);
        assert_eq!(Button::Octal.apply(173), 255);
        assert_eq!(Button::Backspace.apply(26), 2);
        assert_eq!(Button::Backspace.apply(2), 0);
        assert_eq!(Button::Multiply(2).apply(8192), 8192);
    }

    #[test]
    fn test_puzzle_1() {
        assert_eq!(puzzle_1(INPUT), "4268");
    }

    #[test]
    fn test_puzzle_2() {
        assert_eq!(puzzle_2(INPUT), "35332647");
    }
}
