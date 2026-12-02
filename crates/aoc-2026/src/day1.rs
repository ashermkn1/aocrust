use itertools::Itertools;
use std::collections::HashMap;

#[aoc_generator(day1)]
fn parse_input(input: &str) -> HashMap<u32, usize> {
    input.lines().filter_map(|line| line.parse().ok()).counts()
}

#[aoc(day1, part1)]
fn part1(counts: &HashMap<u32, usize>) -> u32 {
    counts
        .keys()
        .sorted_by_key(|id| std::cmp::Reverse(counts[id]))
        .take(3)
        .product()
}

#[aoc(day1, part2)]
fn part2(counts: &HashMap<u32, usize>) -> u32 {
    counts
        .keys()
        .sorted_by_key(|id| counts[id])
        .take(3)
        .product()
}
