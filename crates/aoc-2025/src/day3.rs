
type Bank = Vec<u64>;
#[aoc_generator(day3)]
fn parse_input(input: &str) -> Vec<Bank> {
    input.lines().map(|l| l.chars().map(|c| c.to_digit(10).unwrap() as u64).collect()).collect()
}

fn position_max_first(nums: &[u64]) -> usize {
    let mut idx = 0;
    let mut num = 0;
    for (i, &c) in nums.iter().enumerate() {
        if c > num {
            idx = i;
            num = c;
        }
    }
    idx
}
fn max_joltage(bank: &Bank) -> u64 {
    // exclude last element since it can't form any numbers as the 10s place
    let idx1 = position_max_first(&bank[..bank.len() - 1]);
    let joltage1 = bank[idx1];
    let joltage2 = bank[idx1 + 1..].iter().copied().max().unwrap();
    joltage1 * 10 + joltage2
}

#[aoc(day3, part1)]
fn part1(input: &[Bank]) -> u64 {
    input.iter().map(max_joltage).sum()
}


#[aoc(day3, part2)]
fn part2(input: &[Bank]) -> u64 {
    input.iter().map(|bank| {
        let mut indices = [0; 12];
        for d in 0..12 {
            let end = bank.len() - 11 + d;
            let start = if d == 0 { 0 } else { indices[d - 1] + 1 };
            let range = &bank[start..end];
            indices[d] = position_max_first(range) + start;
        }
        indices.iter().fold(0, |acc, &i| acc * 10 + bank[i])
    }).sum()
}

