use itertools::Itertools;
use std::collections::HashSet;
use std::path::Path;
use tracing::info;

use crate::Answer;

fn part_1(input: &str) -> Option<impl std::string::ToString> {
    let trees = input
        .lines()
        .enumerate()
        .flat_map(|(r, line)| {
            line.chars()
                .enumerate()
                .filter_map(move |(c, cell)| (cell == '#').then_some((r, c)))
        })
        .collect::<HashSet<_>>();
    trees
        .iter()
        .cartesian_product(trees.iter())
        .filter(|((r1, c1), (r2, c2))| r1 < r2 && c1 < c2)
        .filter(|((r1, c1), (r2, c2))| r2 - r1 == c2 - c1)
        .filter(|&(&(r1, c1), &(r2, c2))| trees.contains(&(r1, c2)) && trees.contains(&(r2, c1)))
        .count()
        .into()
}

fn part_2(input: &str) -> Option<impl std::string::ToString> {
    let trees = input
        .lines()
        .enumerate()
        .flat_map(|(r, line)| {
            line.chars()
                .enumerate()
                .filter_map(move |(c, cell)| (cell == '#').then_some((r as i32, c as i32)))
        })
        .collect::<HashSet<_>>();
    trees
        .iter()
        .cartesian_product(trees.iter())
        .filter(|((r1, c1), (r2, c2))| r1 < r2 && c1 <= c2)
        .filter(|((r1, c1), (r2, c2))| {
            let (dr, dc) = (r2 - r1, c2 - c1);
            let (r3, c3) = (r1 + dc, c1 - dr);
            let (r4, c4) = (r2 + dc, c2 - dr);
            trees.contains(&(r3, c3)) && trees.contains(&(r4, c4))
        })
        .count()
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
