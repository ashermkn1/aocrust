use itertools::Itertools;
use std::iter::once;

// Give Red discriminant of 6 so that it has priority for part 2
#[derive(Debug, Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
enum Waypoint {
    Red = 6,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

impl Waypoint {
    fn dist_to(&self, next: Waypoint) -> usize {
        if *self == next {
            6
        } else if next > *self {
            (next as usize) - (*self as usize)
        } else {
            6 + (next as usize) - (*self as usize)
        }
    }
}

impl From<char> for Waypoint {
    fn from(value: char) -> Self {
        match value {
            'r' => Waypoint::Red,
            'o' => Waypoint::Orange,
            'y' => Waypoint::Yellow,
            'g' => Waypoint::Green,
            'b' => Waypoint::Blue,
            'v' => Waypoint::Violet,
            _ => unreachable!("malformed input"),
        }
    }
}
#[aoc_generator(day2)]
fn parse_input(input: &str) -> Vec<Waypoint> {
    once(Waypoint::Red)
        .chain(input.chars().map(Waypoint::from))
        .collect()
}

#[aoc(day2, part1)]
fn part1(input: &[Waypoint]) -> usize {
    input
        .iter()
        .tuple_windows()
        .map(|(from, &to)| from.dist_to(to))
        .sum()
}

#[aoc(day2, part2)]
fn part2(input: &[Waypoint]) -> usize {
    input
        .iter()
        .copied()
        .sorted_by_key(|&waypoint| std::cmp::Reverse(waypoint))
        .tuple_windows()
        .map(|(from, to)| from.dist_to(to))
        .sum()
}
