use itertools::Itertools;
use std::path::Path;
use tracing::info;

use crate::Answer;

const COLORS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn part_1(input: &str) -> Option<impl std::string::ToString> {
    std::iter::once(0)
        .chain(
            input
                .trim()
                .chars()
                .map(|c| COLORS.into_iter().position(|color| c == color).unwrap() as i32),
        )
        .tuple_windows()
        .map(|(cur_pos, next_pos)| {
            let diff = next_pos - cur_pos;
            if diff <= 0 {
                diff + COLORS.len() as i32
            } else {
                diff
            }
        })
        .sum::<i32>()
        .into()
}

fn part_2(input: &str) -> Option<impl std::string::ToString> {
    let char_counts = input.trim().chars().counts();
    char_counts
        .into_iter()
        .map(|(c, count)| {
            let to_add = count * 6 - 1;
            match c {
                'r' => to_add + 1,
                // b is missing so the first v to g is 4 not 5
                'g' => to_add - 1,
                _ => to_add,
            }
        })
        .sum::<usize>()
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
