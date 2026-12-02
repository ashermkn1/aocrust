use itertools::Itertools;
use num::Integer;
use std::ops::RangeInclusive;
use z3::ast::{Ast, Int, Real};
#[derive(Debug, Copy, Clone)]
struct Hailstone {
    pos: (i64, i64, i64),
    velocity: (i64, i64, i64),
}

#[aoc_generator(day24)]
fn parse_input(input: &str) -> Vec<Hailstone> {
    input
        .lines()
        .map(|line| {
            let (pos, vel) = line.split_once(" @ ").expect("malformed input");
            let pos = pos
                .trim()
                .split(", ")
                .filter_map(|x| x.trim().parse().ok())
                .collect_tuple()
                .unwrap();
            let velocity = vel
                .trim()
                .split(", ")
                .filter_map(|x| x.trim().parse().ok())
                .collect_tuple()
                .unwrap();
            Hailstone { pos, velocity }
        })
        .collect()
}

const RANGE: RangeInclusive<i64> = 200_000_000_000_000..=400_000_000_000_000;
#[aoc(day24, part1)]
fn part1(input: &[Hailstone]) -> usize {
    let mut res = 0;
    for (h1, h2) in input.iter().tuple_combinations() {
        let &Hailstone {
            pos: (x1, y1, _),
            velocity: (vx1, vy1, _),
        } = h1;
        let &Hailstone {
            pos: (x2, y2, _),
            velocity: (vx2, vy2, _),
        } = h2;
        let determinant = vy1 * vx2 - vx1 * vy2;
        // no intersection
        if determinant == 0 {
            continue;
        }
        let t1 = (vx2 * (y2 - y1) - vy2 * (x2 - x1)) / determinant;
        let t2 = (vx1 * (y2 - y1) - vy1 * (x2 - x1)) / determinant;
        if t1 < 0 || t2 < 0 {
            continue;
        }

        let x = x1 + vx1 * t1;
        let y = y1 + vy1 * t1;
        if RANGE.contains(&x) && RANGE.contains(&y) {
            res += 1;
        }
    }
    res
}

#[aoc(day24, part2)]
fn part2(input: &[Hailstone]) -> i64 {
    let solver = z3::Solver::new();

    let rock_pos = ["rx", "ry", "rz"].map(|s| Real::fresh_const(s));
    let rock_vel = ["rdx", "rdy", "rdz"].map(|s| Real::fresh_const(s));

    for (
        i,
        &Hailstone {
            pos: (x, y, z),
            velocity: (dx, dy, dz),
        },
    ) in input[..3].iter().enumerate()
    {
        let [x, y, z] = [x, y, z].map(|v| Int::from_i64(v).to_real());
        let [dx, dy, dz] = [dx, dy, dz].map(|v| Int::from_i64(v).to_real());
        let t = Real::new_const(format!("t{i}"));
        // collision equations
        solver.assert((&rock_pos[0] + &rock_vel[0] * &t).eq(&(x + dx * &t)));
        solver.assert((&rock_pos[1] + &rock_vel[1] * &t).eq(&(y + dy * &t)));
        solver.assert((&rock_pos[2] + &rock_vel[2] * &t).eq(&(z + dz * &t)));
    }

    assert_eq!(solver.check(), z3::SatResult::Sat);
    let res = solver
        .get_model()
        .unwrap()
        .eval(&(&rock_pos[0] + &rock_pos[1] + &rock_pos[2]), true)
        .unwrap()
        .to_string();
    res.strip_suffix(".0").unwrap().parse().unwrap()
}
