use std::path::Path;
use tracing::info;

use crate::Answer;

fn min_instructions_to_reproduce(line: &str) -> usize {
    (1..line.len())
        .find(|&instruction_len| {
            (0..instruction_len).all(|i| {
                let mut known = line
                    .chars()
                    .skip(i)
                    .step_by(instruction_len)
                    .filter(|&c| c != '?');
                known.next().is_none_or(|first| known.all(|c| c == first))
            })
        })
        .unwrap_or(line.len())
}

fn part_1(input: &str) -> Option<impl std::string::ToString> {
    input
        .lines()
        .map(min_instructions_to_reproduce)
        .sum::<usize>()
        .into()
}

fn part_2(input: &str) -> Option<impl std::string::ToString> {
    let barcode: String = input.lines().map(str::to_string).collect();
    min_instructions_to_reproduce(&barcode).into()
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
