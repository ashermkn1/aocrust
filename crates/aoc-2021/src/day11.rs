use aoc_utils::grid::Grid;
use aoc_utils::parse::ToDigit;
use aoc_utils::point::{DOWN, LEFT, Point, RIGHT, UP};
use itertools::Itertools;
use std::collections::HashSet;

#[aoc_generator(day11)]
fn parse_input(input: &str) -> Grid<u8> {
    Grid::parse(input).map(|c| c.to_digit().unwrap())
}

fn energize_octopus(
    grid: &mut Grid<u8>,
    flashed: &mut HashSet<Point>,
    todo: &mut Vec<Point>,
    p: Point,
) {
    if grid[p] == 9 {
        grid[p] = 0;
        flashed.insert(p);
        todo.push(p);
    } else {
        grid[p] += 1;
    }
}

fn simulate(grid: &Grid<u8>, to_stop: fn(u32, u32) -> bool) -> (u32, u32) {
    let mut grid = grid.clone();
    let mut flashes = 0;
    let mut total = 0;
    let mut steps = 0;
    let mut flashed = HashSet::with_capacity(100);
    let mut todo = Vec::with_capacity(100);
    while to_stop(flashes, steps) {
        flashes = 0;
        flashed.clear();
        for p in grid.points() {
            energize_octopus(&mut grid, &mut flashed, &mut todo, p)
        }
        while let Some(p) = todo.pop() {
            flashes += 1;
            let nbors = [
                p + UP + LEFT,
                p + UP,
                p + UP + RIGHT,
                p + LEFT,
                p + RIGHT,
                p + DOWN + LEFT,
                p + DOWN,
                p + DOWN + RIGHT,
            ]
            .into_iter()
            .filter(|p| grid.contains(*p))
            .collect_vec();
            for p in nbors {
                if !flashed.contains(&p) {
                    energize_octopus(&mut grid, &mut flashed, &mut todo, p)
                }
            }
        }
        steps += 1;
        total += flashes;
    }
    (total, steps)
}
#[aoc(day11, part1)]
fn part1(input: &Grid<u8>) -> u32 {
    simulate(input, |_, steps| steps < 100).0
}

#[aoc(day11, part2)]
fn part2(input: &Grid<u8>) -> u32 {
    simulate(input, |flashes, _| flashes < 100).1
}
