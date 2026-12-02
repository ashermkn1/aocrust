use aoc_utils::grid::Grid;
use aoc_utils::parse::ToDigit;
use aoc_utils::point::{ORTHOGONAL, Point};
use itertools::Itertools;
use std::collections::{HashSet, VecDeque};

#[aoc_generator(day9)]
fn parse_input(input: &str) -> Grid<u8> {
    Grid::parse(input).map(|c| c.to_digit().unwrap())
}

fn get_low_points(grid: &Grid<u8>) -> impl Iterator<Item = Point> {
    grid.points().filter(|&p| {
        let height = grid[p];
        ORTHOGONAL
            .into_iter()
            .filter_map(|dp| grid.get(p + dp))
            .all(|x| height < *x)
    })
}
#[aoc(day9, part1)]
fn part1(input: &Grid<u8>) -> u32 {
    get_low_points(input).map(|p| (input[p] + 1) as u32).sum()
}

fn explore_basin(grid: &Grid<u8>, start: Point) -> usize {
    let mut todo = VecDeque::from([start]);
    let mut visited = HashSet::from([start]);
    while let Some(p) = todo.pop_front() {
        for next in ORTHOGONAL
            .into_iter()
            .map(|dp| dp + p)
            .filter(|dp| grid.contains(*dp))
        {
            if grid[next] != 9 && grid[next] == grid[p] + 1 && !visited.contains(&next) {
                visited.insert(next);
                todo.push_back(next);
            }
        }
    }
    visited.len()
}
fn flood_fill(grid: &mut Grid<u8>, start: Point) -> usize {
    grid[start] = 9;
    let mut size = 1;
    for p in ORTHOGONAL.map(|dp| start + dp) {
        if grid.contains(p) && grid[p] < 9 {
            size += flood_fill(grid, p);
        }
    }
    size
}

#[aoc(day9, part2)]
fn part2(input: &Grid<u8>) -> usize {
    let mut grid = input.clone();
    let mut basins = Vec::new();
    for p in grid.points() {
        if grid[p] < 9 {
            basins.push(flood_fill(&mut grid, p));
        }
    }
    basins.sort_unstable();
    basins.iter().rev().take(3).product()
}
