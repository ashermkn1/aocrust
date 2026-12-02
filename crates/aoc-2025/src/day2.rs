use std::collections::HashSet;

#[aoc_generator(day2)]
fn parse_input(input: &str) -> Vec<(u64, u64)> {
    input.split(",").map(|line| {
        let (a, b) = line.split_once('-').unwrap();
        (a.parse().unwrap(), b.parse().unwrap())
    }).collect()
}

fn num_digits(num: u64) -> u64 {
    (num.checked_ilog10().unwrap_or(0) + 1) as u64
}

#[aoc(day2, part1)]
fn part1(input: &[(u64, u64)]) -> u64 {
    let mut ids = HashSet::new();
    for &(s, e) in input {
        let sn = num_digits(s);
        let en = num_digits(e);
        // possible number of digits for invalid IDs
        for n in sn.div_ceil(2)..=(en / 2) {
            let base = 10u64.pow(n as u32) + 1;
            for r in s.div_ceil(base)..=(e / base) {
                if num_digits(r) == n {
                    ids.insert(r * base);
                }
            }
        }
    }
    ids.iter().sum()
}

#[aoc(day2, part2)]
fn part2(input: &[(u64, u64)]) -> u64 {
    let mut ids = HashSet::new();
    for &(s, e) in input {
        let sn = num_digits(s);
        let en = num_digits(e);
        // possible number of repetitions
        for m in 2..=en {
            // possible number of digits for invalid IDs
            for n in sn.div_ceil(m)..=(en / m) {
                let base = (10u64.pow((m * n) as u32) - 1) /
                                 (10u64.pow(n as u32) - 1);
                for r in s.div_ceil(base)..=(e / base) {
                    if num_digits(r) == n {
                        ids.insert(r * base);
                    }
                }
            }
        }
    }
    ids.iter().sum()
}

