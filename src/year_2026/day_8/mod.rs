use std::{convert::Infallible, path::Path, str::FromStr};
use tracing::info;

use crate::Answer;

#[derive(Debug)]
struct Password {
    seed: String,
    start: usize,
    length: usize,
}

impl FromStr for Password {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let lines = s.lines().collect::<Vec<_>>();
        let seed_line = lines[0];
        let seed_str = seed_line.split_once(": ").unwrap().1;
        let start_line = lines[1];
        let start_str = start_line.split_once(": ").unwrap().1;
        let length_line = lines[2];
        let length_str = length_line.split_once(": ").unwrap().1;
        Ok(Password {
            seed: seed_str.to_string(),
            start: start_str.parse().unwrap(),
            length: length_str.parse().unwrap(),
        })
    }
}

impl Password {
    fn generate_password(&self) -> String {
        (self.start - 1..(self.start - 1 + self.length))
            .map(|i| find(&self.seed, i))
            .collect()
    }

    fn generate_password_2(&self) -> String {
        let start = self.start + 100000000000000;
        (start - 1..(start - 1 + self.length))
            .map(|i| find(&self.seed, i))
            .collect()
    }
}

fn find(seed: &str, i: usize) -> char {
    if i < seed.len() {
        return seed.as_bytes()[i] as char;
    }
    let mut from_seed = i - (seed.len() - 1);
    let mut iterations = 1;
    while from_seed > iterations {
        from_seed -= iterations;
        iterations += 1;
    }
    let target = iterations * 2 - from_seed - 1;
    find(seed, target)
}

fn part_1(input: &str) -> Option<impl std::string::ToString> {
    let password: Password = input.parse().unwrap();
    password.generate_password().into()
}

fn part_2(input: &str) -> Option<impl std::string::ToString> {
    let password: Password = input.parse().unwrap();
    password.generate_password_2().into()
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
