use crate::day12::Cave::Start;
use std::collections::{HashMap, HashSet};
use std::str::FromStr;

#[derive(Copy, Clone, Hash, Eq, PartialEq, Debug)]
enum Cave {
    Start,
    Big(char),
    Small(char),
    End,
}

impl Cave {
    fn not_big(&self) -> bool {
        match self {
            Cave::Big(_) => false,
            _ => true,
        }
    }
}
impl FromStr for Cave {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(match s {
            "start" => Cave::Start,
            "end" => Cave::End,
            s => {
                let c = s.chars().next().unwrap();
                if c.is_uppercase() {
                    Cave::Big(c)
                } else {
                    Cave::Small(c)
                }
            }
        })
    }
}
#[aoc_generator(day12)]
fn parse_input(input: &str) -> HashMap<Cave, Vec<Cave>> {
    let mut adj: HashMap<_, Vec<_>> = HashMap::new();
    for l in input.lines() {
        let (v, u) = l
            .split_once('-')
            .map(|(v, u)| (v.parse().unwrap(), u.parse().unwrap()))
            .unwrap();
        adj.entry(v).or_default().push(u);
        adj.entry(u).or_default().push(v);
    }
    adj
}

fn count_paths(
    adj: &HashMap<Cave, Vec<Cave>>,
    seen: &mut HashSet<Cave>,
    curr: Cave,
    mut twice: bool,
) -> u32 {
    if curr == Cave::End {
        return 1;
    } else if seen.contains(&curr) {
        if curr == Cave::Start {
            return 0;
        }
        if curr.not_big() {
            if twice {
                twice = false;
            } else {
                return 0;
            }
        }
    }
    seen.insert(curr);
    let mut res = 0;
    for &n in &adj[&curr] {
        res += count_paths(adj, &mut seen.clone(), n, twice);
    }
    res
}

#[aoc(day12, part1)]
fn part1(input: &HashMap<Cave, Vec<Cave>>) -> u32 {
    count_paths(input, &mut HashSet::new(), Start, false)
}

#[aoc(day12, part2)]
fn part2(input: &HashMap<Cave, Vec<Cave>>) -> u32 {
    count_paths(input, &mut HashSet::new(), Start, true)
}
