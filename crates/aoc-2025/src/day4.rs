use aoc_utils::grid::Grid;
use aoc_utils::point::Point;
use itertools::Itertools;

#[aoc_generator(day4)]
fn parse_input(input: &str) -> Grid<u8> {
    Grid::parse(input)
}

fn can_remove(grid: &Grid<u8>, p: Point) -> bool {
    grid[p] == b'@' && grid.neighbors(p).filter(|&&cell| cell == b'@').count() < 4
}

#[aoc(day4, part1)]
fn part1(input: &Grid<u8>) -> usize {
    input.points().filter(|&p| can_remove(input, p)).count()
}

#[aoc(day4, part2)]
fn part2(input: &Grid<u8>) -> usize {
    let mut input = input.clone();
    let mut removed = 0;
    loop {
        let to_remove = input
            .points()
            .filter(|&p| can_remove(&input, p))
            .collect_vec();
        if to_remove.is_empty() {
            break;
        }
        removed += to_remove.len();
        for p in to_remove {
            input[p] = b'.';
        }
    }
    removed
}
