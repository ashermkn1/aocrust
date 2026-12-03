use aoc_utils::grid::Grid;
use itertools::Itertools;

#[aoc_generator(day3)]
fn parse_input(input: &str) -> (u32, u32) {
    let grid = Grid::parse(input);
    let is_tree = |p| grid.get(p).is_some_and(|&c| c == b'#');
    let trees = grid.points().filter(|&p| grid[p] == b'#').collect_vec();

    let mut part1 = 0;
    let mut part2 = 0;
    for (i, &p1) in trees.iter().enumerate() {
        for &p2 in &trees[i + 1..] {
            // break symmetry
            if p1.x < p2.x {
                // vector to other corners
                let orthogonal = (p2 - p1).clockwise();
                if is_tree(p1 + orthogonal) && is_tree(p2 + orthogonal) {
                    // part 1 needs grid-aligned square
                    if p1.y == p2.y {
                        part1 += 1;
                    }
                    part2 += 1;
                }
            }
        }
    }

    (part1, part2)
}

#[aoc(day3, part1)]
fn part1(input: &(u32, u32)) -> u32 {
    input.0
}

#[aoc(day3, part2)]
fn part2(input: &(u32, u32)) -> u32 {
    input.1
}
