use itertools::Itertools;
use std::collections::HashMap;

fn get_overlaps(lines: impl Iterator<Item = (i64, i64, i64, i64)>) -> usize {
    let mut points = HashMap::new();
    for (x1, y1, x2, y2) in lines {
        let dx = (x2 - x1).signum();
        let dy = (y2 - y1).signum();
        let (mut x, mut y) = (x1, y1);
        // need to be inclusive of end points
        while (x, y) != (x2 + dx, y2 + dy) {
            *points.entry((x, y)).or_insert(0) += 1;
            x += dx;
            y += dy;
        }
    }
    points.values().filter(|&&x| x >= 2).count()
}
#[aoc_generator(day5)]
fn parse_input(input: &str) -> Vec<(i64, i64, i64, i64)> {
    input
        .lines()
        .filter_map(|l| {
            l.split(" -> ")
                .flat_map(|s| s.split(','))
                .map(|s| s.parse().unwrap())
                .collect_tuple()
        })
        .collect()
}

#[aoc(day5, part1)]
fn part1(input: &[(i64, i64, i64, i64)]) -> usize {
    get_overlaps(
        input
            .iter()
            .copied()
            .filter(|(x1, y1, x2, y2)| x1 == x2 || y1 == y2),
    )
}

#[aoc(day5, part2)]
fn part2(input: &[(i64, i64, i64, i64)]) -> usize {
    get_overlaps(input.iter().copied())
}
