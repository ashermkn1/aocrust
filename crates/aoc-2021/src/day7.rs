use itertools::Itertools;
use std::cmp::min;

#[aoc_generator(day7)]
fn parse_input(input: &str) -> Vec<u32> {
    input.split(',').map(|x| x.parse().unwrap()).collect()
}

#[aoc(day7, part1)]
fn part1(input: &[u32]) -> u32 {
    let positions = input.iter().copied().sorted().collect_vec();
    let len = positions.len();
    let median = if len % 2 == 0 {
        positions[len / 2]
    } else {
        unreachable!("length not even")
    };
    positions.iter().map(|p| p.abs_diff(median)).sum()
}

#[aoc(day7, part2)]
fn part2(input: &[u32]) -> u32 {
    let fuel = |n| (n * (n + 1)) / 2;
    let mean = (input.iter().sum::<u32>() as f64) / (input.len() as f64);
    min(
        input
            .iter()
            .map(|&pos| fuel(pos.abs_diff(mean.floor() as u32)))
            .sum(),
        input
            .iter()
            .map(|&pos| fuel(pos.abs_diff(mean.ceil() as u32)))
            .sum(),
    )
}
