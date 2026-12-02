#[aoc_generator(day10)]
fn parse_input(input: &str) -> Vec<String> {
    input.lines().map(str::to_owned).collect()
}

#[aoc(day10, part1)]
fn part1(input: &[String]) -> u32 {
    let mut score = 0;
    for line in input {
        let mut stack = Vec::new();
        for c in line.chars() {
            match c {
                '(' | '[' | '{' | '<' => stack.push(c),
                ')' | ']' | '}' | '>' => {
                    let open = stack.pop().unwrap();
                    match (open, c) {
                        ('(', ')') | ('[', ']') | ('{', '}') | ('<', '>') => {}
                        (_, ')') => {
                            score += 3;
                            break;
                        }
                        (_, ']') => {
                            score += 57;
                            break;
                        }
                        (_, '}') => {
                            score += 1197;
                            break;
                        }
                        (_, '>') => {
                            score += 25137;
                            break;
                        }
                        _ => unreachable!(),
                    }
                }
                _ => unreachable!(),
            }
        }
    }
    score
}

#[aoc(day10, part2)]
fn part2(input: &[String]) -> u64 {
    let mut scores = Vec::with_capacity(input.len());
    'lines: for line in input {
        let mut stack = Vec::new();
        for c in line.chars() {
            match c {
                '(' | '[' | '{' | '<' => stack.push(c),
                ')' | ']' | '}' | '>' => {
                    let open = stack.pop().unwrap();
                    match (open, c) {
                        ('(', ')') | ('[', ']') | ('{', '}') | ('<', '>') => {}
                        _ => continue 'lines,
                    }
                }
                _ => unreachable!(),
            }
        }
        let mut score = 0;
        while let Some(c) = stack.pop() {
            score *= 5;
            score += match c {
                '(' => 1,
                '[' => 2,
                '{' => 3,
                '<' => 4,
                _ => unreachable!(),
            }
        }
        scores.push(score);
    }
    scores.sort_unstable();
    scores[scores.len() / 2]
}
