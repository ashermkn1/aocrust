use aoc_utils::grid::Grid;
use aoc_utils::point::Point;

#[aoc_generator(day6)]
fn parse_input(input: &str) -> Grid<u8> {
    Grid::parse(input)
}

#[aoc(day6, part1)]
fn part1(grid: &Grid<u8>) -> u64 {
    let bottom = grid.height - 1;
    let mut res = 0;
    let mut right = grid.width;
    for left in (0..grid.width)
        .rev()
        .filter(|&x| grid[Point::new(x as i64, bottom as i64)] != b' ')
    {
        let nums = (0..bottom)
            .map(|y| (left..right).fold(0, |num, x| fold_num(grid, num, x as i64, y as i64)));
        res += if grid[Point::new(left as i64, bottom as i64)] == b'+' {
            nums.sum::<u64>()
        } else {
            nums.product()
        };
        right = left - 1;
    }
    res
}

#[aoc(day6, part2)]
fn part2(grid: &Grid<u8>) -> u64 {
    let bottom = grid.height - 1;
    let mut res = 0;
    let mut right = grid.width;
    for left in (0..grid.width)
        .rev()
        .filter(|&x| grid[Point::new(x as i64, bottom as i64)] != b' ')
    {
        let nums = (left..right)
            .map(|x| (0..bottom).fold(0, |num, y| fold_num(grid, num, x as i64, y as i64)));
        res += if grid[Point::new(left as i64, bottom as i64)] == b'+' {
            nums.sum::<u64>()
        } else {
            nums.product()
        };
        right = left - 1;
    }
    res
}

fn fold_num(grid: &Grid<u8>, num: u64, x: i64, y: i64) -> u64 {
    let digit = grid[Point::new(x, y)];
    if digit == b' ' {
        num
    } else {
        10 * num + u64::from(digit - b'0')
    }
}
