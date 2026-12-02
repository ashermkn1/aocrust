use itertools::Itertools;
use std::collections::HashSet;

type Input = Vec<(Vec<HashSet<char>>, [HashSet<char>; 4])>;

fn unique_len(segments: &HashSet<char>) -> Option<u32> {
    match segments.len() {
        2 => Some(1),
        3 => Some(7),
        4 => Some(4),
        7 => Some(8),
        _ => None,
    }
}
#[aoc_generator(day8)]
fn parse_input(input: &str) -> Input {
    input
        .lines()
        .map(|line| {
            let (digits, code) = line.split_once(" | ").unwrap();
            let code = code
                .split_ascii_whitespace()
                .map(|d| d.chars().collect())
                .collect_array::<4>()
                .unwrap();
            (
                digits
                    .split_ascii_whitespace()
                    .map(|s| s.chars().collect())
                    .collect(),
                code,
            )
        })
        .collect()
}

#[aoc(day8, part1)]
fn part1(input: &Input) -> usize {
    input
        .iter()
        .map(|(_, digits)| digits.iter().filter_map(|d| unique_len(d)).count())
        .sum()
}

fn decode_segment(seg: &HashSet<char>, one: &HashSet<char>, four: &HashSet<char>) -> usize {
    match (
        seg.len(),
        seg.intersection(one).count(),
        seg.intersection(four).count(),
    ) {
        (2, 2, 2) => 1,
        (5, 1, 2) => 2,
        (5, 2, 3) => 3,
        (4, 2, 4) => 4,
        (5, 1, 3) => 5,
        (6, 1, 3) => 6,
        (3, 2, 2) => 7,
        (7, 2, 4) => 8,
        (6, 2, 4) => 9,
        (6, 2, 3) => 0,
        _ => unreachable!(),
    }
}

#[aoc(day8, part2)]
fn part2(input: &Input) -> usize {
    input
        .iter()
        .map(|(codes, output)| {
            let four = codes.iter().find(|s| s.len() == 4).unwrap();
            let one = codes.iter().find(|s| s.len() == 2).unwrap();
            let mut res = 0;
            for out in output {
                res *= 10;
                res += decode_segment(out, one, four);
            }
            res
        })
        .sum()
}
