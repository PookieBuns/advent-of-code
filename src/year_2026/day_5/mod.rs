use std::{collections::HashSet, convert::Infallible, path::Path, str::FromStr};
use tracing::info;

use crate::Answer;

#[derive(Debug, Clone, Copy)]
enum Button {
    Append(i32),
    Multiply(i32),
    Divide(i32),
    Replace(i32, i32),
    ToOctal,
    Backspace,
}

impl FromStr for Button {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.trim_start_matches('[').trim_end_matches(']');
        if let Some(to_multiply) = s.strip_prefix('*') {
            return Ok(Button::Multiply(to_multiply.parse().unwrap()));
        }
        if let Some(to_divide) = s.strip_prefix('/') {
            return Ok(Button::Divide(to_divide.parse().unwrap()));
        }
        if let Some((from, to)) = s.split_once("->") {
            return Ok(Button::Replace(from.parse().unwrap(), to.parse().unwrap()));
        }
        let button = match s {
            "oct" => Button::ToOctal,
            "bksp" => Button::Backspace,
            _ => Button::Append(s.parse().unwrap()),
        };
        Ok(button)
    }
}

impl Button {
    fn apply(&self, n: i32) -> i32 {
        match self {
            Button::Append(a) => n * 10 + a,
            Button::Multiply(m) => n * m,
            Button::Divide(d) => n / d,
            Button::Replace(f, t) => n
                .to_string()
                .replace(&f.to_string(), &t.to_string())
                .parse()
                .unwrap(),
            Button::ToOctal => format!("{n:o}").parse().unwrap(),
            Button::Backspace => n / 10,
        }
    }
}

fn generate(cur: i32, remain: i32, buttons: &[Button]) -> HashSet<i32> {
    if remain == 0 {
        return HashSet::from([cur]);
    }
    // Do nothing
    let mut possible = HashSet::new();
    possible.extend(&generate(cur, remain - 1, buttons));
    for button in buttons {
        let next = button.apply(cur);
        possible.extend(&generate(next, remain - 1, buttons));
    }
    possible
}

fn part_1(input: &str) -> Option<impl std::string::ToString> {
    let buttons = input
        .trim()
        .split(' ')
        .map(|s| s.parse().unwrap())
        .collect::<Vec<Button>>();
    generate(0, 3, &buttons).into_iter().sum::<i32>().into()
}

fn generate_2(cur: i32, buttons: &[Button], seen: &mut HashSet<i32>) {
    if seen.contains(&cur) {
        return;
    }
    seen.insert(cur);
    for button in buttons {
        let next = button.apply(cur);
        if next > 9999 {
            continue;
        }
        generate_2(next, buttons, seen);
    }
}

fn part_2(input: &str) -> Option<impl std::string::ToString> {
    let buttons = input
        .trim()
        .split(' ')
        .map(|s| s.parse().unwrap())
        .collect::<Vec<Button>>();
    let mut numbers = HashSet::new();
    generate_2(0, &buttons, &mut numbers);
    numbers.into_iter().sum::<i32>().into()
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
