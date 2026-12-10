use itertools::Itertools;
use std::io::Write;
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

fn fix(board: &mut [Vec<char>]) -> bool {
    let rows = board.len();
    let cols = board[0].len();
    let to_print = (0..rows)
        .cartesian_product(0..cols)
        .filter(|&(r, c)| board[r][c] == '.')
        .filter_map(|(r, c)| {
            let connects = get_connects(board, r, c);
            let possible = connects.get_possible_trace();
            if possible.len() == 1 {
                return Some((r, c, possible.into_iter().next().unwrap()));
            }
            None
        })
        .collect::<Vec<(usize, usize, char)>>();
    if to_print.is_empty() {
        return false;
    }
    to_print.into_iter().for_each(|(r, c, to_fill)| {
        board[r][c] = to_fill;
    });
    true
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

fn print(board: &[Vec<char>]) {
    board.iter().for_each(|row| {
        let s: String = row.iter().collect();
        println!("{s}");
    });
}

fn part_1(input: &str) -> Option<impl std::string::ToString> {
    let mut grid: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();
    while fix(&mut grid) {
        continue;
    }
    print_time(&grid).into()
}

fn try_fix_determined(
    board: &mut [Vec<char>],
    cur: (usize, usize),
    seen: &mut HashSet<(usize, usize)>,
) -> bool {
    let (r, c) = cur;
    let mut possible = match board[r][c] {
        '|' => HashSet::from([(r - 1, c), (r + 1, c)]),
        '-' => HashSet::from([(r, c - 1), (r, c + 1)]),
        'F' => HashSet::from([(r + 1, c), (r, c + 1)]),
        '7' => HashSet::from([(r + 1, c), (r, c - 1)]),
        'L' => HashSet::from([(r - 1, c), (r, c + 1)]),
        'J' => HashSet::from([(r - 1, c), (r, c - 1)]),
        _ => unreachable!(),
    };
    possible = &possible - seen;
    match possible.into_iter().next() {
        None => {
            let rows = board.len();
            let cols = board[0].len();
            let dmged = board
                .iter()
                .map(|row| row.iter().filter(|c| **c == '#').count())
                .sum::<usize>();
            seen.len() == rows * cols - dmged
        }
        Some(next) => try_fix(board, next, seen),
    }
}

fn try_fix(
    board: &mut [Vec<char>],
    cur: (usize, usize),
    seen: &mut HashSet<(usize, usize)>,
) -> bool {
    seen.insert(cur);
    let (r, c) = cur;
    let ans = if board[r][c] == '.' {
        let connects = get_connects(board, r, c);
        let possible = connects.get_possible_trace();
        for trace in possible {
            board[r][c] = trace;
            if try_fix_determined(board, cur, seen) {
                return true;
            }
            board[r][c] = '.';
        }
        false
    } else {
        try_fix_determined(board, cur, seen)
    };
    seen.remove(&cur);
    ans
}

fn write_to_file(board: &[Vec<char>], path: &str, clean: bool) {
    let mut file = std::fs::File::create(path).unwrap();
    for row in board {
        let mut s: String = row.iter().collect::<String>();
        if clean {
            s = s
                .replace("F", "┌")
                .replace("7", "┐")
                .replace("L", "└")
                .replace("J", "┘");
        }
        writeln!(file, "{s}").unwrap();
    }
}

fn part_2(input: &str) -> Option<impl std::string::ToString> {
    let mut grid: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();
    while fix(&mut grid) {
        continue;
    }
    println!("fix");
    write_to_file(&grid, "src/year_2026/day_9/part_2.txt", false);
    write_to_file(&grid, "src/year_2026/day_9/part2_clean.txt", true);
    let a = try_fix(&mut grid, (1, 1), &mut HashSet::new());
    assert!(a);
    print_time(&grid).into()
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
