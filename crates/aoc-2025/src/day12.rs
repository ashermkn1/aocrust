#[derive(Copy, Clone, Debug)]
struct Region {
    width: usize,
    length: usize,
    presents: usize,
}

#[aoc_generator(day12)]
fn parse_input(input: &str) -> Vec<Region> {
    let regions = input.split("\n\n").last().unwrap();
    regions
        .lines()
        .map(|line| {
            let (region, presents) = line.split_once(": ").unwrap();
            let presents = presents
                .split_ascii_whitespace()
                .map(|s| s.parse::<usize>().unwrap())
                .sum();
            let (width, length) = region.split_once("x").unwrap();
            let width = width.parse().unwrap();
            let length = length.parse().unwrap();
            Region {
                width,
                length,
                presents,
            }
        })
        .collect()
}

#[aoc(day12, part1)]
fn part1(input: &[Region]) -> usize {
    input
        .iter()
        .filter(|&&r| {
            let boxes = (r.length / 3) * (r.width / 3);
            boxes >= r.presents
        })
        .count()
}

#[aoc(day12, part2)]
fn part2(input: &[Region]) -> u32 {
    todo!()
}
