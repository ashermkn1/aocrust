fn simulate(fish: &[u64; 9], days: u64) -> u64 {
    let mut fish = *fish;
    for _ in 0..days {
        let mut next = [0; 9];
        next[..8].copy_from_slice(&fish[1..9]);
        next[6] += fish[0];
        next[8] += fish[0];
        fish = next;
    }
    fish.iter().sum()
}
#[aoc_generator(day6)]
fn parse_input(input: &str) -> [u64; 9] {
    let mut fish = [0; 9];
    for x in input.split(',').map(|s| s.parse::<usize>().unwrap()) {
        fish[x] += 1;
    }
    fish
}

#[aoc(day6, part1)]
fn part1(input: &[u64; 9]) -> u64 {
    simulate(input, 80)
}

#[aoc(day6, part2)]
fn part2(input: &[u64; 9]) -> u64 {
    simulate(input, 256)
}
