#[aoc_generator(day1)]
fn parse_input(input: &str) -> Vec<i32> {
    input
        .lines()
        .map(|l| {
            let (c, n) = l.split_at(1);
            let n = n.parse::<i32>().unwrap();
            match c {
                "L" => -n,
                "R" => n,
                _ => unreachable!("Invalid Input"),
            }
        })
        .collect()
}

#[aoc(day1, part1)]
fn part1(input: &[i32]) -> u32 {
    let mut curr = 50;
    let mut count = 0;
    for &rot in input {
        curr = (curr + rot).rem_euclid(100);
        if curr == 0 {
            count += 1;
        }
    }
    count
}

#[aoc(day1, part2)]
fn part2(input: &[i32]) -> i32 {
    let mut curr = 50;
    let mut count = 0;
    for &rot in input {
        if rot < 0 {
            let rev = (100 - curr) % 100;
            count += (rev - rot) / 100;
        } else {
            count += (curr + rot) / 100;
        }
        let new = (curr + rot).rem_euclid(100);
        println!("{curr} -> {new} via {rot}, {count}");
        curr = new;
    }
    count
}
