use std::str::FromStr;

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
enum Cmd {
    Forward(u32),
    Down(u32),
    Up(u32),
}

impl FromStr for Cmd {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (cmd, value) = s.split_once(' ').unwrap();
        let value = value.parse().map_err(|_| ())?;
        match cmd {
            "forward" => Ok(Self::Forward(value)),
            "down" => Ok(Self::Down(value)),
            "up" => Ok(Self::Up(value)),
            _ => Err(()),
        }
    }
}

#[aoc_generator(day2)]
fn parse_input(input: &str) -> Vec<Cmd> {
    input.lines().map(|s| s.parse().unwrap()).collect()
}

#[aoc(day2, part1)]
fn part1(input: &[Cmd]) -> u32 {
    let mut position = 0;
    let mut depth = 0;
    for &cmd in input {
        match cmd {
            Cmd::Forward(x) => {
                position += x;
            }
            Cmd::Down(x) => {
                depth += x;
            }
            Cmd::Up(x) => {
                depth -= x;
            }
        }
    }
    position * depth
}

#[aoc(day2, part2)]
fn part2(input: &[Cmd]) -> u32 {
    let mut position = 0;
    let mut depth = 0;
    let mut aim = 0;
    for &cmd in input {
        match cmd {
            Cmd::Forward(x) => {
                position += x;
                depth += aim * x;
            }
            Cmd::Down(x) => {
                aim += x;
            }
            Cmd::Up(x) => {
                aim -= x;
            }
        }
    }
    position * depth
}
