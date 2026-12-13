use std::path::Path;
use tracing::info;

use crate::Answer;

fn parse_op(op: &str) -> Box<dyn Fn(i64) -> i64> {
    match op.split_whitespace().collect::<Vec<_>>()[..] {
        [_, "+", n] => {
            let n: i64 = n.parse().unwrap();
            Box::new(move |x| x + n)
        }
        [n, "-", _] => {
            let n: i64 = n.parse().unwrap();
            Box::new(move |x| n - x)
        }
        _ => unreachable!("bad op: {op}"),
    }
}

fn parse_cond(cond: &str) -> Box<dyn Fn(i64) -> bool> {
    match cond.split_whitespace().collect::<Vec<_>>()[..] {
        [_, ">", n] => {
            let n: i64 = n.parse().unwrap();
            Box::new(move |x| x > n)
        }
        [_, "<", n] => {
            let n: i64 = n.parse().unwrap();
            Box::new(move |x| x < n)
        }
        _ => unreachable!("bad condition: {cond}"),
    }
}

fn to_fn(line: &str) -> Box<dyn Fn(i64) -> i64> {
    let expr = line.split_once(" = ").unwrap().1;
    match expr.split_once(" if ") {
        Some((op, cond)) => {
            let (op, cond) = (parse_op(op), parse_cond(cond));
            Box::new(move |x| if cond(x) { op(x) } else { x })
        }
        None => parse_op(expr),
    }
}

fn part_1(input: &str) -> Option<impl std::string::ToString> {
    input.lines().map(to_fn).fold(2026, |acc, f| f(acc)).into()
}

fn part_2(input: &str) -> Option<impl std::string::ToString> {
    None::<i32>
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
