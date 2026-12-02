use std::cmp::Ordering;

#[aoc_generator(day3)]
fn parse_input(input: &str) -> Vec<String> {
    input.lines().map(str::to_owned).collect()
}

#[aoc(day3, part1)]
fn part1(input: &[String]) -> u32 {
    let num_bits = input.first().unwrap().chars().count();
    let len = input.len();
    let mut counts = vec![0; num_bits];
    for code in input.iter() {
        for (i, c) in code.chars().enumerate() {
            if c == '1' {
                counts[i] += 1;
            }
        }
    }

    let gamma = counts
        .iter()
        .map(|i| *i > len / 2)
        .map(|b| if b { '1' } else { '0' })
        .collect::<String>();
    let epsilon = gamma
        .chars()
        .map(|c| if c == '1' { '0' } else { '1' })
        .collect::<String>();
    let gamma = u32::from_str_radix(&gamma, 2).unwrap();
    let epsilon = u32::from_str_radix(&epsilon, 2).unwrap();
    gamma * epsilon
}

fn get_rating(codes: &[String], default: char) -> u32 {
    let mut candidates = codes.to_vec();
    let num_bits = candidates.first().unwrap().chars().count();
    for i in 0..num_bits {
        let count = candidates.len();
        let default_count = candidates
            .iter()
            .filter(|s| s.chars().nth(i).unwrap() == default)
            .count();
        let rest_count = count - default_count;
        let target_bit = match default_count.cmp(&rest_count) {
            Ordering::Less => '0',
            Ordering::Equal => default,
            Ordering::Greater => '1',
        };
        candidates.retain(|s| s.chars().nth(i).unwrap() == target_bit);
        if candidates.len() == 1 {
            return u32::from_str_radix(&candidates[0], 2).unwrap();
        }
    }
    unreachable!("bad input")
}
#[aoc(day3, part2)]
fn part2(input: &[String]) -> u32 {
    get_rating(input, '1') * get_rating(input, '0')
}
