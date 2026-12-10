use anyhow::Result;
use itertools::Itertools;
use std::{collections::HashSet, path::Path};
use tracing::info;

use crate::Answer;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Connects {
    up: Connect,
    down: Connect,
    left: Connect,
    right: Connect,
}

fn get_connects(board: &[Vec<char>], r: usize, c: usize) -> Connects {
    let (lr, lc) = (r, c.wrapping_sub(1));
    let left = board.get(lr).and_then(|row| row.get(lc)).unwrap_or(&'#');
    let connect_left = match left {
        'F' | 'L' | '-' => Connect::Must,
        '.' => Connect::Maybe,
        _ => Connect::Cant,
    };
    let (rr, rc) = (r, c.wrapping_add(1));
    let right = board.get(rr).and_then(|row| row.get(rc)).unwrap_or(&'#');
    let connect_right = match right {
        '7' | 'J' | '-' => Connect::Must,
        '.' => Connect::Maybe,
        _ => Connect::Cant,
    };
    let (ur, uc) = (r.wrapping_sub(1), c);
    let up = board.get(ur).and_then(|row| row.get(uc)).unwrap_or(&'#');
    let connect_up = match up {
        'F' | '7' | '|' => Connect::Must,
        '.' => Connect::Maybe,
        _ => Connect::Cant,
    };
    let (dr, dc) = (r.wrapping_add(1), c);
    let down = board.get(dr).and_then(|row| row.get(dc)).unwrap_or(&'#');
    let connect_down = match down {
        'L' | 'J' | '|' => Connect::Must,
        '.' => Connect::Maybe,
        _ => Connect::Cant,
    };
    Connects {
        up: connect_up,
        down: connect_down,
        left: connect_left,
        right: connect_right,
    }
}

impl Connects {
    fn get_possible_trace(&self) -> HashSet<char> {
        let mut possible = HashSet::from(['|', '-', 'F', '7', 'L', 'J']);
        let up_possible = HashSet::from(['|', 'L', 'J']);
        let down_possible = HashSet::from(['|', 'F', '7']);
        let left_possible = HashSet::from(['-', '7', 'J']);
        let right_possible = HashSet::from(['-', 'F', 'L']);
        match self.up {
            Connect::Cant => {
                possible = &possible - &up_possible;
            }
            Connect::Must => {
                possible = &possible & &up_possible;
            }
            Connect::Maybe => {}
        }
        match self.down {
            Connect::Cant => {
                possible = &possible - &down_possible;
            }
            Connect::Must => {
                possible = &possible & &down_possible;
            }
            Connect::Maybe => {}
        }
        match self.left {
            Connect::Cant => {
                possible = &possible - &left_possible;
            }
            Connect::Must => {
                possible = &possible & &left_possible;
            }
            Connect::Maybe => {}
        }
        match self.right {
            Connect::Cant => {
                possible = &possible - &right_possible;
            }
            Connect::Must => {
                possible = &possible & &right_possible;
            }
            Connect::Maybe => {}
        }
        possible
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Connect {
    Cant,
    Maybe,
    Must,
}

fn fix_trace_and_validate(
    board: &mut [Vec<char>],
    r: usize,
    c: usize,
    trace: char,
    expected: usize,
) -> Result<()> {
    board[r][c] = trace;
    let start = (r, c);
    let mut prev = (r, c);
    let mut cur = (r, c);
    let mut count = 0;
    loop {
        let (r, c) = cur;
        let trace = board[r][c];
        let possible = match trace {
            '|' => [(r - 1, c), (r + 1, c)],
            '-' => [(r, c - 1), (r, c + 1)],
            'F' => [(r + 1, c), (r, c + 1)],
            '7' => [(r + 1, c), (r, c - 1)],
            'L' => [(r - 1, c), (r, c + 1)],
            'J' => [(r - 1, c), (r, c - 1)],
            '.' => return Ok(()),
            _ => unreachable!(),
        };
        let next = if prev == possible[0] {
            possible[1]
        } else {
            possible[0]
        };
        count += 1;
        prev = cur;
        cur = next;
        if cur == start {
            if count != expected {
                return Err(anyhow::anyhow!(
                    "Trace does not cover all cells, expected {expected}, got {count}"
                ));
            }
            return Ok(());
        }
    }
}

fn fix_once(board: &mut [Vec<char>], expected: usize) -> Result<bool> {
    let rows = board.len();
    let cols = board[0].len();
    let to_print = (0..rows)
        .cartesian_product(0..cols)
        .filter(|&(r, c)| board[r][c] == '.')
        .filter_map(|(r, c)| {
            let connects = get_connects(board, r, c);
            let possible = connects.get_possible_trace();
            match possible.len() {
                0 => Err(anyhow::anyhow!("No possible trace for cell ({r}, {c})")),
                1 => Ok(Some((r, c, possible.into_iter().next().unwrap()))),
                _ => Ok(None),
            }
            .transpose()
        })
        .collect::<Result<Vec<(usize, usize, char)>>>()?;
    if to_print.is_empty() {
        return Ok(false);
    }
    for (r, c, to_fill) in to_print {
        fix_trace_and_validate(board, r, c, to_fill, expected)?;
    }
    Ok(true)
}

fn fix(board: &mut [Vec<char>], expected: usize) -> Result<()> {
    while fix_once(board, expected)? {}
    Ok(())
}

fn print_time(board: &[Vec<char>]) -> usize {
    let rows = board.len();
    let cols = board[0].len();
    (0..rows)
        .cartesian_product(0..cols)
        .filter(|&(r, c)| !matches!(board[r][c], '.' | '#'))
        .map(|(r, c)| {
            let trace = board[r][c];
            let position_factor = 1 + r + 1000 * c;
            let t = match trace {
                '|' => 2,
                '-' => 3,
                'F' => 5,
                '7' => 7,
                'L' => 11,
                'J' => 13,
                _ => unreachable!("{trace}"),
            };
            t * position_factor
        })
        .sum()
}

fn part_1(input: &str) -> Option<impl std::string::ToString> {
    let mut board: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();
    let rows = board.len();
    let cols = board[0].len();
    let dmged = board
        .iter()
        .map(|row| row.iter().filter(|c| **c == '#').count())
        .sum::<usize>();
    let expected = rows * cols - dmged;
    fix(&mut board, expected).unwrap();
    print_time(&board).into()
}

fn fix_2(board: &mut [Vec<char>], expected: usize) -> Result<()> {
    fix(board, expected)?;
    let least_option = (0..board.len())
        .cartesian_product(0..board[0].len())
        .filter(|&(r, c)| board[r][c] == '.')
        .map(|(r, c)| {
            let connects = get_connects(board, r, c);
            let possible = connects.get_possible_trace();
            (possible, (r, c))
        })
        .min_by_key(|(possible, _)| possible.len());
    let Some((possible, (r, c))) = least_option else {
        return Ok(());
    };
    for trace in possible {
        let mut board_copy = board.to_vec();
        if fix_trace_and_validate(&mut board_copy, r, c, trace, expected).is_ok()
            && fix_2(&mut board_copy, expected).is_ok()
        {
            board.clone_from_slice(&board_copy);
            return Ok(());
        }
    }
    Err(anyhow::anyhow!("No valid trace found"))
}

fn part_2(input: &str) -> Option<impl std::string::ToString> {
    let mut board: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();
    let rows = board.len();
    let cols = board[0].len();
    let dmged = board
        .iter()
        .map(|row| row.iter().filter(|c| **c == '#').count())
        .sum::<usize>();
    let expected = rows * cols - dmged;
    fix_2(&mut board, expected).unwrap();
    print_time(&board).into()
}

pub fn solve() -> Answer {
    let cur_dir = Path::new(file!()).parent().unwrap();
    let file_path = cur_dir.join("input.txt");
    let input = std::fs::read_to_string(file_path).unwrap();
    let part_1_start_time = std::time::Instant::now();
    let part_1 = part_1(&input);
    let part_1_elapsed_time = part_1_start_time.elapsed();
    info!("Done with part 1 in {:?}", part_1_elapsed_time);
    let part_2_start_time = std::time::Instant::now();
    let part_2 = part_2(&input);
    let part_2_elapsed_time = part_2_start_time.elapsed();
    info!("Done with part 2 in {:?}", part_2_elapsed_time);
    Answer::from_parts(part_1, part_2)
}
