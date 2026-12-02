use aoc_utils::union_find::UnionFind;
use itertools::Itertools;

type Pair = (usize, usize, u64);
#[derive(Eq, PartialEq, Hash, Copy, Clone, Debug)]
struct Junction {
    x: i64,
    y: i64,
    z: i64,
}

impl Junction {
    fn parse(str: &str) -> Self {
        let (x, y, z) = str.split(',').collect_tuple().unwrap();
        Self {
            x: x.parse().unwrap(),
            y: y.parse().unwrap(),
            z: z.parse().unwrap(),
        }
    }
    fn dist(&self, other: &Self) -> u64 {
        let dx = self.x.abs_diff(other.x);
        let dy = self.y.abs_diff(other.y);
        let dz = self.z.abs_diff(other.z);
        dx * dx + dy * dy + dz * dz
    }
}

type Input = (Vec<Junction>, Vec<Pair>);
#[aoc_generator(day8)]
fn parse_input(input: &str) -> Input {
    let boxes = input.lines().map(Junction::parse).collect_vec();
    let mut pairs = Vec::with_capacity(boxes.len() * (boxes.len() - 1));
    for (i, &b1) in boxes.iter().enumerate() {
        for (j, &b2) in boxes.iter().enumerate().skip(i + 1) {
            pairs.push((i, j, b1.dist(&b2)))
        }
    }
    pairs.sort_unstable_by_key(|(_, _, dist)| *dist);
    (boxes, pairs)
}

#[aoc(day8, part1)]
fn part1(input: &Input) -> usize {
    let (boxes, pairs) = input;
    let mut uf = UnionFind::from_iter(boxes.iter().copied());
    for &(i, j, _) in pairs.iter().take(1000) {
        uf.union(boxes[i], boxes[j]);
    }
    uf.nodes()
        .map(|node| node.size())
        .sorted_unstable()
        .rev()
        .take(3)
        .product()
}

#[aoc(day8, part2)]
fn part2(input: &Input) -> i64 {
    let (boxes, pairs) = input;
    let mut uf = UnionFind::from_iter(boxes.iter().copied());
    for &(i, j, _) in pairs {
        uf.union(boxes[i], boxes[j]);
        if uf.num_trees() == 1 {
            return boxes[i].x * boxes[j].x;
        }
    }
    unreachable!()
}
