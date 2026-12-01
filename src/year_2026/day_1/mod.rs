use itertools::Itertools;
use std::path::Path;
use std::str::FromStr;
use tracing::info;

use crate::Answer;

fn part_1(input: &str) -> Option<impl std::string::ToString> {
    let counts = input
        .lines()
        .map(|line| i32::from_str(line).unwrap())
        .counts();
    let top_3 = counts
        .into_iter()
        .k_largest_by_key(3, |(_num, count)| *count);
    let product = top_3.map(|(num, _count)| num).product::<i32>();
    product.into()
}

fn part_2(input: &str) -> Option<impl std::string::ToString> {
    let counts = input
        .lines()
        .map(|line| i32::from_str(line).unwrap())
        .counts();
    let bot_3 = counts
        .into_iter()
        .k_smallest_by_key(3, |(_num, count)| *count);
    let product = bot_3.map(|(num, _count)| num).product::<i32>();
    product.into()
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
