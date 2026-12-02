use itertools::Itertools;
use std::collections::{HashMap, HashSet, VecDeque};

type Input = Vec<Vec<usize>>;

fn to_index(s: &str) -> usize {
    s.bytes()
        .take(3)
        .fold(0, |acc, b| 26 * acc + (b - b'a') as usize)
}

#[aoc_generator(day11)]
fn parse_input(input: &str) -> Input {
    let mut graph = vec![vec![]; 26 * 26 * 26];
    for line in input.lines() {
        let (src, nbors) = line.split_once(": ").unwrap();
        graph[to_index(src)].extend(nbors.split_ascii_whitespace().map(to_index));
    }
    graph
}

#[aoc(day11, part1)]
fn part1(input: &Input) -> usize {
    count_paths(input, "you", "out")
}

fn count_paths(graph: &Input, source: &str, dest: &str) -> usize {
    let mut cache = vec![None; graph.len()];
    dfs(graph, to_index(source), to_index(dest), &mut cache)
}

fn dfs(graph: &Input, source: usize, dest: usize, cache: &mut [Option<usize>]) -> usize {
    if source == dest {
        return 1;
    }
    match cache[source] {
        None => {
            let result = graph[source]
                .iter()
                .map(|&node| dfs(graph, node, dest, cache))
                .sum();
            cache[source] = Some(result);
            result
        }
        Some(res) => res,
    }
}

#[aoc(day11, part2)]
fn part2(input: &Input) -> usize {
    count_paths(input, "svr", "dac")
        * count_paths(input, "dac", "fft")
        * count_paths(input, "fft", "out")
        + count_paths(input, "svr", "fft")
            * count_paths(input, "fft", "dac")
            * count_paths(input, "dac", "out")
}
