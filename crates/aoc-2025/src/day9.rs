use aoc_utils::grid::Grid;
use aoc_utils::point::{LEFT, ORIGIN, ORTHOGONAL, Point, UP};
use itertools::Itertools;
use std::collections::{HashMap, HashSet, VecDeque};

#[aoc_generator(day9)]
fn parse_input(input: &str) -> Vec<Point> {
    input
        .lines()
        .map(|line| {
            let (x, y) = line.split_once(',').unwrap();
            Point::new(x.parse().unwrap(), y.parse().unwrap())
        })
        .collect()
}
fn area(p1: &Point, p2: &Point) -> u64 {
    (p2.x.abs_diff(p1.x) + 1) * (p2.y.abs_diff(p1.y) + 1)
}
#[aoc(day9, part1)]
fn part1(input: &[Point]) -> u64 {
    input
        .iter()
        .tuple_combinations()
        .map(|(p1, p2)| area(p1, p2))
        .max()
        .unwrap()
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
enum Color {
    Outside,
    Inside,
    Unknown,
}

fn flood_fill(grid: &mut Grid<Color>, start: Point, to: Color) {
    let mut todo = VecDeque::from([start]);
    let target = grid[start];
    grid[start] = to;
    while let Some(p) = todo.pop_front() {
        for next in ORTHOGONAL.map(|o| p + o) {
            if grid.contains(next) && grid[next] == target {
                grid[next] = to;
                todo.push_back(next);
            }
        }
    }
}

fn compress<F>(points: &[Point], by: F) -> HashMap<i64, i64>
where
    F: Fn(Point) -> i64,
{
    let mut coords = points.iter().map(|p| by(*p)).collect_vec();
    // add these so that we can always go to the left/right of the polygon
    coords.push(i64::MIN);
    coords.push(i64::MAX);
    coords.sort_unstable();
    coords.dedup();
    coords
        .into_iter()
        .enumerate()
        .map(|(i, p)| (p, i as i64))
        .collect()
}

fn minmax(p1: Point, p2: Point) -> (i64, i64, i64, i64) {
    (
        p1.x.min(p2.x),
        p1.y.min(p2.y),
        p1.x.max(p2.x),
        p1.y.max(p2.y),
    )
}

#[aoc(day9, part2)]
fn part2(input: &[Point]) -> u64 {
    let compressedx = compress(input, |p| p.x);
    let compressedy = compress(input, |p| p.y);
    let shrunk = input
        .iter()
        .map(|p| Point::new(compressedx[&p.x], compressedy[&p.y]))
        .collect_vec();
    // flood fill
    // color boundary of polygon
    let mut grid = Grid::new(compressedy.len(), compressedx.len(), Color::Unknown);
    for (&p1, &p2) in shrunk.iter().circular_tuple_windows() {
        let (x1, y1, x2, y2) = minmax(p1, p2);
        for x in x1..=x2 {
            for y in y1..=y2 {
                grid[Point::new(x, y)] = Color::Inside;
            }
        }
    }
    // color outside
    let mut todo = VecDeque::from([ORIGIN]);
    while let Some(p) = todo.pop_front() {
        for next in ORTHOGONAL.map(|o| p + o) {
            if grid.contains(next) && grid[next] == Color::Unknown {
                grid[next] = Color::Outside;
                todo.push_back(next);
            }
        }
    }

    let mut sum_table = grid.same_size_with(0u64);
    // skip top row and left column for summed area table
    for y in 1..sum_table.height {
        for x in 1..sum_table.width {
            let p = Point::from_usize(x, y);
            let value = u64::from(grid[p] != Color::Outside);
            sum_table[p] =
                value + sum_table[p + UP] + sum_table[p + LEFT] - sum_table[p + UP + LEFT];
        }
    }
    let mut res = 0;
    for ((i, &p1), (j, &p2)) in shrunk.iter().enumerate().tuple_combinations() {
        let (x1, y1, x2, y2) = minmax(p1, p2);
        let expected = area(&p1, &p2);
        let actual = sum_table[Point::new(x2, y2)]
            - sum_table[Point::new(x2, y1 - 1)]
            - sum_table[Point::new(x1 - 1, y2)]
            + sum_table[Point::new(x1 - 1, y1 - 1)];
        if expected == actual {
            res = res.max(area(&input[i], &input[j]));
        }
    }
    res
}
