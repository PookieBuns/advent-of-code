use itertools::Itertools;
use rayon::prelude::*;
use std::{
    collections::{BinaryHeap, HashSet, VecDeque},
    path::Path,
};
use tracing::info;

use crate::Answer;

type Coord = (usize, usize);

const DIRS: [(isize, isize); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

fn shortest_path_to_shelter(start: Coord, grid: &[Vec<char>]) -> usize {
    let mut deque = VecDeque::new();
    let mut seen = HashSet::new();
    deque.push_back((0, start));
    while let Some((d, (r, c))) = deque.pop_front() {
        if grid[r][c] == 'S' {
            return d;
        }
        if !seen.insert((r, c)) {
            continue;
        }
        for (dr, dc) in DIRS {
            let (nr, nc) = (r.wrapping_add_signed(dr), c.wrapping_add_signed(dc));
            if nr >= grid.len() {
                continue;
            }
            if nc >= grid[0].len() {
                continue;
            }
            if grid[nr][nc] == '#' {
                continue;
            }
            deque.push_back((d + 1, (nr, nc)));
        }
    }
    usize::MAX
}

fn part_1(input: &str) -> Option<impl std::string::ToString> {
    input
        .split("\n\n")
        .map(|grid_str| {
            let grid: Vec<Vec<char>> = grid_str
                .lines()
                .map(|line| line.chars().collect())
                .collect();
            let rows = grid.len();
            let cols = grid[0].len();
            (0..rows)
                .cartesian_product(0..cols)
                .filter(|&(r, c)| grid[r][c] == '@')
                .map(|coord| shortest_path_to_shelter(coord, &grid))
                .sum::<usize>()
        })
        .product::<usize>()
        .into()
}

fn get_score(coords: &[Coord], shelters: &[Coord]) -> i32 {
    std::iter::zip(coords, shelters)
        .map(|(coord, shelter)| (shelter.1 - coord.1) + (shelter.0 - coord.0))
        .max()
        .unwrap() as i32
    // shelters
    //     .iter()
    //     .map(|shelter| shelter.1.abs_diff(coord.1) + shelter.0.abs_diff(coord.0))
    //     .min()
    //     .unwrap() as i32
}

fn shortest_broadcast_path_to_shelter(
    start: Vec<Coord>,
    shelters: Vec<Coord>,
    grid: &[Vec<char>],
) -> usize {
    let mut deque = BinaryHeap::new();
    let mut seen = HashSet::new();
    let start_score = get_score(&start, &shelters);
    deque.push(((-start_score, 0), start));
    while let Some(((_score, d), coords)) = deque.pop() {
        if coords.iter().all(|&(r, c)| grid[r][c] == 'S') {
            return -d as usize;
        }
        if !seen.insert(coords.clone()) {
            continue;
        }
        for (dr, dc) in DIRS {
            let next_coords = coords
                .iter()
                .map(|&(r, c)| {
                    let (nr, nc) = (r.wrapping_add_signed(dr), c.wrapping_add_signed(dc));
                    if grid[nr][nc] == '#' {
                        return (r, c);
                    }
                    (nr, nc)
                })
                .collect::<Vec<_>>();
            let next_score = get_score(&next_coords, &shelters);
            deque.push(((-next_score + d - 1, d - 1), next_coords));
        }
    }
    usize::MAX
}

fn part_2(input: &str) -> Option<impl std::string::ToString> {
    input
        .split("\n\n")
        .collect::<Vec<_>>()
        .into_par_iter()
        .map(|grid_str| {
            let grid: Vec<Vec<char>> = grid_str
                .lines()
                .map(|line| line.chars().collect())
                .collect();
            let rows = grid.len();
            let cols = grid[0].len();
            let starts = (0..rows)
                .cartesian_product(0..cols)
                .filter(|&(r, c)| grid[r][c] == '@')
                .collect::<Vec<_>>();
            let shelters = (0..rows)
                .cartesian_product(0..cols)
                .filter(|&(r, c)| grid[r][c] == 'S')
                .collect::<Vec<_>>();
            shortest_broadcast_path_to_shelter(starts, shelters, &grid)
        })
        .product::<usize>()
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
