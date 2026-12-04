fn load_input(input: &str) -> Vec<&str> {
    input.lines().filter(|l| !l.is_empty()).collect()
}

fn number_instruction_seq(seq: &str) -> usize {
    seq.len()
}

fn resolve_esared(barcode: &str, seq: &str, j: usize) -> char {
    let mut resolved = None;
    for i in 0..=barcode.len() / seq.len() {
        if let Some(b) = barcode.chars().nth(i * seq.len() + j) {
            match b {
                '?' => {
                    continue;
                }
                _ => {
                    if resolved.is_none() {
                        resolved = Some(b);
                    } else if resolved.unwrap() == b {
                        continue;
                    } else {
                        resolved = Some('*'); // invalid
                    }
                }
            }
        }
    }
    resolved.unwrap_or('?')
}

fn number_instruction(barcode: &str) -> usize {
    let mut seq = String::new();
    let colors = barcode
        .chars()
        .filter(|&c| c != '?')
        .collect::<std::collections::BTreeSet<_>>()
        .len();
    for c in barcode.chars() {
        // try make barcode
        if seq.len() >= colors.max(1)
            && barcode.chars().enumerate().all(|(i, c)| {
                let bc = seq.chars().nth(i % seq.len()).unwrap();
                c == bc || bc == '?' || c == '?'
            })
        {
            // resolve '?'s in seq
            let resolved_seq: String = seq
                .chars()
                .enumerate()
                .map(|(j, c)| match c {
                    '*' => c,
                    '?' => resolve_esared(barcode, &seq, j),
                    c => c,
                })
                .collect();

            if !resolved_seq.contains('*') {
                return number_instruction_seq(&resolved_seq);
            }
        }

        seq.push(c);
    }

    number_instruction_seq(barcode)
}

pub fn puzzle_1(input: &str) -> String {
    let mut count = 0;
    for line in load_input(input) {
        let n = number_instruction(line);
        count += n;
    }

    count.to_string()
}

pub fn puzzle_2(input: &str) -> String {
    let line = input.replace('\n', "");
    number_instruction(&line).to_string()
}

#[cfg(test)]
mod tests {

    const INPUT_1: &str = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";
    const INPUT_2: &str = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";

    use super::*;

    #[test]
    fn test_number_instructions() {
        assert_eq!(number_instruction("rgbrgbrgbr"), 3);
        assert_eq!(number_instruction("?rv"), 2);
        assert_eq!(number_instruction("o??v???y"), 5);
        assert_eq!(number_instruction("??bg?v??"), 4);
        assert_eq!(number_instruction("??b?????"), 1);
        assert_eq!(number_instruction("y??vo"), 5);
        assert_eq!(number_instruction("r????rv"), 4);
        assert_eq!(number_instruction("??bbyb?"), 3);
    }
    #[test]
    fn test_puzzle_1() {
        assert_eq!(puzzle_1(INPUT_1), "16");
    }

    #[test]
    fn test_puzzle_2() {
        assert_eq!(puzzle_2(INPUT_2), "16");
    }
}
