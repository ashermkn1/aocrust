use fxhash::{FxHashMap, FxHashSet};
use itertools::Itertools;
use std::collections::VecDeque;

type Input = FxHashMap<String, FxHashSet<String>>;

#[aoc_generator(day25)]
fn parse_input(input: &str) -> Input {
    let mut adj = FxHashMap::default();

    for line in input.lines() {
        let (node, edges) = line
            .split_once(": ")
            .map(|(a, b)| (a.to_string(), b.to_string()))
            .unwrap();
        let edges: Vec<_> = edges.split_ascii_whitespace().map(str::to_string).collect();
        let forward: &mut FxHashSet<String> = adj.entry(node.clone()).or_default();
        for edge in &edges {
            forward.insert(edge.clone());
        }

        for edge in &edges {
            let backward = adj.entry(edge.clone()).or_default();
            backward.insert(node.clone());
        }
    }
    adj
}

#[aoc(day25, part1)]
fn part1(input: &Input) -> usize {
    let mut freqs = FxHashMap::default();
    let mut seen = FxHashSet::default();
    let mut todo = VecDeque::new();
    for start in input.keys() {
        todo.push_back(start.as_str());
        seen.insert(start.as_str());
        while let Some(pos) = todo.pop_front() {
            for next in &input[pos] {
                if seen.insert(&next) {
                    let key = if pos < next { [pos, next] } else { [next, pos] };
                    freqs.entry(key).and_modify(|e| *e += 1).or_insert(1);
                    todo.push_back(next.as_str());
                }
            }
        }
        seen.clear();
        todo.clear();
    }

    let cut_edges = freqs
        .into_iter()
        .sorted_unstable_by_key(|e| -e.1)
        .take(3)
        .map(|e| e.0)
        .collect::<Vec<_>>();

    let start = input.keys().next().unwrap().as_str();
    let mut size = 1;
    todo.push_back(start);
    seen.insert(start);
    while let Some(pos) = todo.pop_front() {
        for next in &input[pos] {
            let key = if pos < next { [pos, next] } else { [next, pos] };
            if cut_edges.contains(&key) {
                continue;
            }

            if seen.insert(next) {
                size += 1;
                todo.push_back(next.as_str());
            }
        }
    }
    size * (input.len() - size)
}
