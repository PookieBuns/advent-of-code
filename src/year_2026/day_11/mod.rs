use std::ops::Range;
use std::{convert::Infallible, path::Path, str::FromStr};
use tracing::info;

use crate::Answer;

#[derive(Debug)]
enum Op {
    Add(i64),
    Sub(i64),
}

impl FromStr for Op {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.split_whitespace().collect::<Vec<_>>()[..] {
            [_, "+", n] => {
                let n: i64 = n.parse().unwrap();
                Ok(Op::Add(n))
            }
            [n, "-", _] => {
                let n: i64 = n.parse().unwrap();
                Ok(Op::Sub(n))
            }
            _ => unreachable!(),
        }
    }
}

impl Op {
    fn apply(&self, x: i64) -> i64 {
        match self {
            Op::Add(n) => x + n,
            Op::Sub(n) => n - x,
        }
    }

    fn apply_backwards(&self, x: Range<i64>) -> Range<i64> {
        match self {
            Op::Add(n) => x.start - n..x.end - n,
            Op::Sub(n) => n - x.end + 1..n - x.start + 1,
        }
    }
}

#[derive(Debug)]
enum Cond {
    Greater(i64),
    Less(i64),
}

impl FromStr for Cond {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.split_whitespace().collect::<Vec<_>>()[..] {
            [_, ">", n] => {
                let n: i64 = n.parse().unwrap();
                Ok(Cond::Greater(n))
            }
            [_, "<", n] => {
                let n: i64 = n.parse().unwrap();
                Ok(Cond::Less(n))
            }
            _ => unreachable!(),
        }
    }
}

impl Cond {
    fn apply(&self, x: i64) -> bool {
        match self {
            Cond::Greater(n) => x > *n,
            Cond::Less(n) => x < *n,
        }
    }
}

#[derive(Debug)]
struct Instruction {
    op: Op,
    cond: Option<Cond>,
}

impl FromStr for Instruction {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.split_once(" = ").unwrap().1;
        let (op, cond) = match s.split_once(" if ") {
            Some((op, cond)) => (op.parse().unwrap(), Some(cond.parse().unwrap())),
            None => (s.parse().unwrap(), None),
        };
        Ok(Instruction { op, cond })
    }
}

fn normalize(ranges: &mut Vec<Range<i64>>) {
    ranges.sort_unstable_by_key(|x| x.start);
    ranges.dedup_by(|x, p| {
        if x.start <= p.end {
            p.end = p.end.max(x.end);
            true
        } else {
            false
        }
    });
}

impl Instruction {
    fn apply(&self, x: i64) -> i64 {
        match &self.cond {
            Some(cond) => {
                if cond.apply(x) {
                    self.op.apply(x)
                } else {
                    x
                }
            }
            None => self.op.apply(x),
        }
    }

    fn apply_backwards(&self, possible: Vec<Range<i64>>) -> Vec<Range<i64>> {
        let mut r = match &self.cond {
            Some(cond) => possible
                .into_iter()
                .flat_map(|r| {
                    let r_before = self.op.apply_backwards(r.clone());
                    let (sat_range, no_sat_range) = match *cond {
                        Cond::Less(lt) => {
                            (r_before.start..r_before.end.min(lt), r.start.max(lt)..r.end)
                        }
                        Cond::Greater(ge) => (
                            r_before.start.max(ge + 1)..r_before.end,
                            r.start..r.end.min(ge + 1),
                        ),
                    };
                    vec![sat_range, no_sat_range]
                        .into_iter()
                        .filter(|x| !x.is_empty())
                })
                .collect(),
            None => possible
                .into_iter()
                .map(|x| self.op.apply_backwards(x))
                .collect(),
        };
        normalize(&mut r);
        r
    }
}

fn part_1(input: &str) -> Option<impl std::string::ToString> {
    input
        .lines()
        .map(|line| line.parse::<Instruction>().unwrap())
        .fold(2026, |acc, f| f.apply(acc))
        .into()
}

fn part_2(input: &str) -> Option<impl std::string::ToString> {
    let start = 2026..2027;
    input
        .lines()
        .map(|line| line.parse::<Instruction>().unwrap())
        .rev()
        .fold(vec![start], |acc, f| f.apply_backwards(acc))
        .into_iter()
        .map(|r| r.end - r.start)
        .sum::<i64>()
        .into()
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
