use std::collections::HashMap;
use itertools::Itertools;

#[aoc_generator(day1)]
fn parse_input(input: &str) -> Vec<u32> {
    input.lines().filter_map(|line| line.parse().ok()).collect()
}

#[aoc(day1, part1)]
fn part1(input: &[u32]) -> u32 {
    let mut counts: HashMap<u32, usize> = HashMap::new();
    for &id in input {
        *counts.entry(id).or_default() += 1;
    }
    input.iter().copied().sorted_by_key(|id| -(counts[id] as i64))
        .take(3).product()
}

#[aoc(day1, part2)]
fn part2(input: &[u32]) -> u32 {
    todo!()
}

