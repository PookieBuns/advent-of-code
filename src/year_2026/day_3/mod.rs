use itertools::Itertools;
use std::path::Path;
use tracing::info;

use crate::Answer;

fn part_1(input: &str) -> Option<impl std::string::ToString> {
    let grid = input
        .lines()
        .map(|line| line.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();
    let trees = grid
        .iter()
        .enumerate()
        .flat_map(|(i, row)| {
            row.iter()
                .enumerate()
                .filter_map(move |(j, &cell)| (cell == '#').then_some((i, j)))
        })
        .collect::<Vec<_>>();
    trees
        .iter()
        .cartesian_product(trees.iter())
        .filter(|((r1, c1), (r2, c2))| r1 < r2 && c1 < c2)
        .filter(|((r1, c1), (r2, c2))| r2 - r1 == c2 - c1)
        .filter(|((r1, c1), (r2, c2))| grid[*r1][*c2] == '#' && grid[*r2][*c1] == '#')
        .count()
        .into()
}

fn part_2(input: &str) -> Option<impl std::string::ToString> {
    let grid = input
        .lines()
        .map(|line| line.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();
    let trees = grid
        .iter()
        .enumerate()
        .flat_map(|(i, row)| {
            row.iter()
                .enumerate()
                .filter_map(move |(j, &cell)| (cell == '#').then_some((i, j)))
        })
        .collect::<Vec<_>>();
    trees
        .iter()
        .cartesian_product(trees.iter())
        .filter(|((r1, c1), (r2, c2))| r1 < r2 && c1 <= c2)
        .filter(|((r1, c1), (r2, c2))| {
            let mr = (r1 + r2) as f32 / 2.0;
            let mc = (c1 + c2) as f32 / 2.0;
            let dr = mr - *r1 as f32;
            let dc = mc - *c1 as f32;
            let r3 = mr - dc;
            if r3.fract() != 0.0 {
                return false;
            }
            let r3 = r3 as i32;
            let c3 = mc + dr;
            if c3.fract() != 0.0 {
                return false;
            }
            let c3 = c3 as i32;
            let r4 = mr + dc;
            if r4.fract() != 0.0 {
                return false;
            }
            let r4 = r4 as i32;
            let c4 = mc - dr;
            if c4.fract() != 0.0 {
                return false;
            }
            let c4 = c4 as i32;
            if r3 < 0 || r3 >= grid.len() as i32 {
                return false;
            }
            if c3 < 0 || c3 >= grid[0].len() as i32 {
                return false;
            }
            if r4 < 0 || r4 >= grid.len() as i32 {
                return false;
            }
            if c4 < 0 || c4 >= grid[0].len() as i32 {
                return false;
            }
            if grid[r3 as usize][c3 as usize] != '#' {
                return false;
            }
            if grid[r4 as usize][c4 as usize] != '#' {
                return false;
            }
            true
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
