use std::cmp::min;
use aoc_utils::grid::Grid;
use aoc_utils::point::Point;

#[aoc_generator(day3)]
fn parse_input(input: &str) -> Grid<u8> {
    Grid::parse(input)
}

#[aoc(day3, part1)]
fn part1(input: &Grid<u8>) -> usize {
    let (height, width) = (input.height, input.width);
    input.points().map(|p| {
        let edge_dist = min(height - (p.y as usize), width - (p.x as usize));
        let mut squares = 0;
        for size in 1..edge_dist {
            let corners = [p, p + Point::from_usize(size, 0), p + Point::from_usize(0, size), p + Point::from_usize(size, size)];
            if corners.iter().all(|&corner| input.get(corner).is_some_and(|&c| c == b'#')) {
                squares += 1;
            }
        }
        squares
    }).sum()
}

#[aoc(day3, part2)]
fn part2(input: &Grid<u8>) -> u32 {
    todo!()
}
