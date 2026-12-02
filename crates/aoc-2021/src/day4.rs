use aoc_utils::grid::Grid;
use aoc_utils::point::Point;

const BOARD_SIZE: usize = 5;
type Input = (Vec<u32>, Vec<Grid<(u32, bool)>>);

#[aoc_generator(day4)]
fn parse_input(input: &str) -> Input {
    let mut blocks = input.split("\n\n");
    let nums = blocks
        .next()
        .unwrap()
        .split(',')
        .map(|s| s.parse().unwrap())
        .collect();
    let boards = blocks
        .map(|block| {
            let board = block
                .split_ascii_whitespace()
                .map(|x| (x.parse::<u32>().unwrap(), false))
                .collect();
            Grid {
                width: BOARD_SIZE,
                height: BOARD_SIZE,
                bytes: board,
            }
        })
        .collect();
    (nums, boards)
}

fn is_win(board: &Grid<(u32, bool)>, last: Point) -> bool {
    let mut row = (0..BOARD_SIZE).map(|x| board[Point::new(x as i64, last.y)]);
    let mut col = (0..BOARD_SIZE).map(|y| board[Point::new(last.x, y as i64)]);
    row.all(|(_, marked)| marked) || col.all(|(_, marked)| marked)
}

fn sum_unmarked(board: &Grid<(u32, bool)>) -> u32 {
    board
        .iter()
        .filter(|(_, marked)| !marked)
        .map(|&(x, _)| x)
        .sum::<u32>()
}

#[aoc(day4, part1)]
fn part1(input: &Input) -> u32 {
    let (nums, boards) = input;
    let mut boards = boards.to_vec();
    for &num in nums {
        for board in boards.iter_mut() {
            if let Some(p) = board.find((num, false)) {
                board[p] = (num, true);
                // check win condition
                if is_win(board, p) {
                    return num * sum_unmarked(board);
                }
            }
        }
    }
    unreachable!("nobody wins :(")
}

#[aoc(day4, part2)]
fn part2(input: &Input) -> u32 {
    let (nums, boards) = input;
    let mut boards = boards.to_vec();
    let mut res = 0;
    for &num in nums {
        let boards_left = boards.len();
        boards.retain_mut(|board| {
            if let Some(p) = board.find((num, false)) {
                board[p] = (num, true);
                // check win condition
                let won = is_win(board, p);
                if won && boards_left == 1 {
                    res = num * sum_unmarked(board);
                }
                return !won;
            }
            true
        });
        if boards.is_empty() {
            return res;
        }
    }
    res
}
