use aoc_utils::grid::Grid;

#[aoc_generator(day7)]
fn parse_input(input: &str) -> (u64, u64) {
    let grid = Grid::parse(input);
    let start = grid.find(b'S').unwrap();
    let mut splits = 0;
    let mut beams = vec![0; grid.width];
    beams[start.x as usize] = 1;
    for p in grid.points() {
        if grid[p] == b'^' {
            splits += if beams[p.x as usize] != 0 { 1 } else { 0 };
            beams[p.x as usize - 1] += beams[p.x as usize];
            beams[p.x as usize + 1] += beams[p.x as usize];
            beams[p.x as usize] = 0;
        }
    }
    (splits, beams.iter().sum())
}

#[aoc(day7, part1)]
fn part1(input: &(u64, u64)) -> u64 {
    input.0
}

#[aoc(day7, part2)]
fn part2(input: &(u64, u64)) -> u64 {
    input.1
}
