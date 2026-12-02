use aoc_utils::point::Point;

enum Fold {
    Vertical(i32),
    Horizontal(i32),
}

struct Input {
    points: Vec<Point>,
    folds: Vec<Fold>,
}

#[aoc_generator(day13)]
fn parse_input(input: &str) -> Input {
    let (points, folds) = input.split_once("\n\n").unwrap();
    let points = points
        .lines()
        .map(|l| {
            let (x, y) = l.split_once(',').unwrap();
            Point::new(x.parse().unwrap(), y.parse().unwrap())
        })
        .collect();
    let folds = folds
        .lines()
        .map(|l| match l.split_once('=').unwrap() {
            ("fold along x", x) => Fold::Vertical(x.parse().unwrap()),
            ("fold along y", y) => Fold::Horizontal(y.parse().unwrap()),
            _ => unreachable!(),
        })
        .collect();
    Input { points, folds }
}

#[aoc(day13, part1)]
fn part1(input: &Input) -> u32 {}

#[aoc(day13, part2)]
fn part2(input: &Input) -> u32 {
    todo!()
}
