use itertools::Itertools;
use std::ops::Range;

type Input = (Vec<Range<u64>>, Vec<u64>);

#[aoc_generator(day5)]
fn parse_input(input: &str) -> Input {
    let (intervals, ids) = input.split_once("\n\n").unwrap();
    let ids = ids
        .lines()
        .map(|id| id.parse().unwrap())
        .sorted_unstable()
        .collect_vec();
    let intervals = intervals
        .lines()
        .map(|line| {
            let (start, end) = line.split_once("-").unwrap();
            (start.parse::<u64>().unwrap(), end.parse::<u64>().unwrap())
        })
        .sorted_unstable()
        .collect_vec();
    let mut range = 0..0;
    let mut merged = Vec::new();
    // merge the intervals, +1 for exclusive
    for (from, to) in intervals {
        if from < range.end {
            range.end = range.end.max(to + 1);
        } else {
            merged.push(range);
            range = from..to + 1;
        }
    }
    merged.push(range);
    (merged, ids)
}

#[aoc(day5, part1)]
fn part1((ranges, ids): &Input) -> usize {
    let position = |id: u64| ids.binary_search(&id).unwrap_or_else(|e| e);
    ranges
        .iter()
        .map(|range| position(range.end) - position(range.start))
        .sum()
}

#[aoc(day5, part2)]
fn part2((ranges, _): &Input) -> u64 {
    ranges.iter().map(|range| range.end - range.start).sum()
}
