use itertools::Itertools;
use std::cmp::min;
use std::collections::HashMap;

#[derive(Debug, Eq, PartialEq)]
struct Machine {
    lights: u64,
    buttons: Vec<u64>,
    joltages: Vec<u64>,
}

#[aoc_generator(day10)]
fn parse_input(input: &str) -> Vec<Machine> {
    input
        .lines()
        .map(|line| {
            let toks = line.split_ascii_whitespace().collect_vec();
            let last = toks.len() - 1;
            let lights = toks[0][1..]
                .bytes()
                .enumerate()
                .fold(0, |acc, (i, b)| acc | (u64::from(b == b'#') << i));
            let joltages = toks[last]
                .trim_start_matches('{')
                .trim_end_matches('}')
                .split(',')
                .map(|j| j.parse().unwrap())
                .collect_vec();
            let buttons = toks[1..last]
                .iter()
                .map(|s| {
                    s.trim_start_matches('(')
                        .trim_end_matches(')')
                        .split(',')
                        .map(|n| n.parse::<u64>().unwrap())
                        .fold(0, |acc, i| acc | (1 << i))
                })
                .collect();
            Machine {
                lights,
                buttons,
                joltages,
            }
        })
        .collect()
}

#[aoc(day10, part1)]
fn part1(input: &[Machine]) -> usize {
    let mut res = 0;
    for Machine {
        lights, buttons, ..
    } in input
    {
        for n in 1..=buttons.len() {
            if buttons
                .iter()
                .combinations(n)
                .any(|pressed| pressed.iter().fold(0, |acc, &&x| acc ^ x) == *lights)
            {
                res += n;
                break;
            }
        }
    }
    res
}

#[aoc(day10, part2)]
fn part2(input: &[Machine]) -> u64 {
    input.iter().map(solve_joltages).sum()
}

fn solve_joltages(
    Machine {
        buttons, joltages, ..
    }: &Machine,
) -> u64 {
    fn solve_aux(
        patterns: &HashMap<u64, HashMap<Vec<u64>, u64>>,
        joltages: &[u64],
        cache: &mut HashMap<Vec<u64>, u64>,
    ) -> u64 {
        if cache.contains_key(joltages) {
            // println!("Cache contains {:} at {joltages:?}", cache[joltages]);
            return cache[joltages];
        }
        if joltages.iter().all(|&x| x == 0) {
            return 0;
        }
        let mut res = 1_000_000u64;
        for (pattern, &cost) in patterns[&parity_pattern(joltages)].iter() {
            if pattern
                .iter()
                .zip_eq(joltages)
                .all(|(&press, &joltage)| press <= joltage)
            {
                // println!("pressing {pattern:?} ({cost} buttons) on {joltages:?}");
                let new_joltages = joltages
                    .iter()
                    .zip_eq(pattern)
                    .map(|(&joltage, &press)| (joltage - press) / 2)
                    .collect_vec();
                res = res.min(cost + 2 * solve_aux(patterns, &new_joltages, cache));
            }
        }
        // println!("Found optimal {res} for {joltages:?}");
        cache
            .entry(joltages.to_vec())
            .and_modify(|x| *x = min(*x, res))
            .or_insert(res);
        res
    }
    let normalized = normalize_buttons(buttons, joltages);
    let patterns = compile_patterns(&normalized, joltages);
    let mut cache = HashMap::new();
    solve_aux(&patterns, joltages, &mut cache)
}

#[inline]
fn parity_pattern(nums: &[u64]) -> u64 {
    nums.iter()
        .enumerate()
        .fold(0, |acc, (i, &x)| acc | ((x % 2) << i))
}

fn compile_patterns(
    buttons: &[Vec<u64>],
    joltages: &[u64],
) -> HashMap<u64, HashMap<Vec<u64>, u64>> {
    // parity patterns are from 0 to (1 << joltages.len())
    let mut patterns =
        HashMap::from_iter((0u64..(1 << joltages.len())).map(|i| (i, HashMap::new())));
    // we can always press no buttons if the joltages are already even
    patterns
        .get_mut(&0)
        .unwrap()
        .insert(vec![0; joltages.len()], 0);
    for n in 1..=buttons.len() {
        for pressed in buttons.iter().combinations(n) {
            let mut effect = vec![0; pressed[0].len()];
            for &button in pressed.iter() {
                for i in 0..button.len() {
                    effect[i] += button[i];
                }
            }
            let parity = parity_pattern(&effect);
            if !patterns[&parity].contains_key(&effect) {
                patterns.get_mut(&parity).unwrap().insert(effect, n as u64);
            }
        }
    }
    patterns
}

// turn buttons into vector of pressed/not pressed to make it easier to compose them
fn normalize_buttons(buttons: &[u64], joltages: &[u64]) -> Vec<Vec<u64>> {
    let mut normalized = vec![vec![0; joltages.len()]; buttons.len()];
    for (i, &button) in buttons.iter().enumerate() {
        for j in 0..joltages.len() {
            if button & (1 << j) != 0 {
                normalized[i][j] = 1;
            }
        }
    }
    normalized
}
