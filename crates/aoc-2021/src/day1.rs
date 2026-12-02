use itertools::Itertools;

#[aoc_generator(day1)]
fn parse_input(input: &str) -> Vec<u32> {
    input.lines().map(|s| s.parse::<u32>().unwrap()).collect()
}

#[aoc(day1, part1)]
fn part1(input: &[u32]) -> u32 {
    input.windows(2).filter(|&w| w[0] < w[1]).count() as u32
}

#[aoc(day1, part2)]
fn part2(input: &[u32]) -> u32 {
    input
        .windows(3)
        .map::<u32, _>(|window| window.iter().sum())
        .tuple_windows()
        .filter(|(a, b)| b > a)
        .count() as u32
}
