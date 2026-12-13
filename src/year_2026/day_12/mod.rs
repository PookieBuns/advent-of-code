use cached::proc_macro::cached;
use itertools::Itertools;
use std::{
    collections::{BinaryHeap, HashMap, HashSet, VecDeque},
    path::Path,
};
use strum::{EnumIter, IntoEnumIterator};
use tracing::info;

use crate::Answer;

#[derive(Debug)]
struct Room {
    name: char,
    recursive: Vec<Vec<char>>,
    mundane: Vec<Vec<char>>,
}

#[derive(Debug, Clone, Copy, EnumIter, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Dir {
    Up,
    Down,
    Left,
    Right,
}

impl Dir {
    fn to_dr_dc(self) -> (isize, isize) {
        match self {
            Self::Up => (-1, 0),
            Self::Down => (1, 0),
            Self::Left => (0, -1),
            Self::Right => (0, 1),
        }
    }
}

type Costs = [[usize; 4]; 4];

const BASE_COSTS: Costs = [[0, 1, 1, 1], [1, 0, 1, 1], [1, 1, 0, 1], [1, 1, 1, 0]];

fn shortest_path(
    start: (usize, usize),
    start_dir: Dir,
    end: (usize, usize),
    end_dir: Dir,
    grid: &[Vec<char>],
    costs: &[Vec<Costs>],
) -> usize {
    let mut heap = BinaryHeap::new();
    let mut seen = HashSet::new();
    heap.push((0isize, start, start_dir, false));
    while let Some((d, cur, cur_dir, done)) = heap.pop() {
        if done {
            return -d as usize;
        }
        if !seen.insert((cur, cur_dir)) {
            continue;
        }
        let (r, c) = cur;
        let cur_cost = costs[r][c];
        if cur == end {
            let exit = cur_cost[cur_dir as usize][end_dir as usize];
            if exit != usize::MAX {
                heap.push((d.saturating_sub_unsigned(exit), cur, cur_dir, true));
            }
        }
        for dir in Dir::iter() {
            let (dr, dc) = dir.to_dr_dc();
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
            let travel_cost = cur_cost[cur_dir as usize][dir as usize];
            if travel_cost == usize::MAX {
                continue;
            }
            let next_dir = match dir {
                Dir::Up => Dir::Down,
                Dir::Down => Dir::Up,
                Dir::Left => Dir::Right,
                Dir::Right => Dir::Left,
            };
            heap.push((
                d.saturating_sub_unsigned(travel_cost),
                (nr, nc),
                next_dir,
                false,
            ));
        }
    }
    usize::MAX
}

impl Room {
    fn from_str(s: &str) -> Self {
        let parts = s.split("\n\n").collect_vec();
        let name_str = parts[0];
        let name = name_str.split('"').nth(1).unwrap().chars().next().unwrap();
        let recursive_str = parts[1];
        let recursive = recursive_str
            .lines()
            .map(|line| line.chars().collect_vec())
            .collect_vec();
        let mundane_str = parts[2];
        let mundane = mundane_str
            .lines()
            .map(|line| line.chars().collect_vec())
            .collect_vec();
        Self {
            name,
            recursive,
            mundane,
        }
    }

    fn to_shortest_paths(&self) -> [[usize; 4]; 4] {
        let mut output = [[0; 4]; 4];
        for (from, to) in Dir::iter().cartesian_product(Dir::iter()) {
            if from == to {
                continue;
            }
            let start = match from {
                Dir::Up => (0, self.mundane[0].len() / 2),
                Dir::Down => (self.mundane.len() - 1, self.mundane[0].len() / 2),
                Dir::Left => (self.mundane.len() / 2, 0),
                Dir::Right => (self.mundane.len() / 2, self.mundane[0].len() - 1),
            };
            let end = match to {
                Dir::Up => (0, self.mundane[0].len() / 2),
                Dir::Down => (self.mundane.len() - 1, self.mundane[0].len() / 2),
                Dir::Left => (self.mundane.len() / 2, 0),
                Dir::Right => (self.mundane.len() / 2, self.mundane[0].len() - 1),
            };
            let base_costs = vec![vec![BASE_COSTS; self.mundane[0].len()]; self.mundane.len()];
            let shortest_path = shortest_path(start, from, end, to, &self.mundane, &base_costs);
            output[from as usize][to as usize] = shortest_path;
        }
        output
    }
}

#[cached(key = "(char, usize)", convert = r#"{ (room_id, recurse) }"#)]
fn shortest_paths(room_id: char, rooms: &HashMap<char, Room>, recurse: usize) -> Costs {
    let room = rooms.get(&room_id).unwrap();
    if recurse == 0 {
        return room.to_shortest_paths();
    }
    let costs = room
        .recursive
        .iter()
        .map(|r| {
            r.iter()
                .map(|&c| shortest_paths(c, rooms, recurse - 1))
                .collect_vec()
        })
        .collect_vec();
    let mut output = [[0; 4]; 4];
    for (from, to) in Dir::iter().cartesian_product(Dir::iter()) {
        if from == to {
            continue;
        }
        let start = match from {
            Dir::Up => (0, room.recursive[0].len() / 2),
            Dir::Down => (room.recursive.len() - 1, room.recursive[0].len() / 2),
            Dir::Left => (room.recursive.len() / 2, 0),
            Dir::Right => (room.recursive.len() / 2, room.recursive[0].len() - 1),
        };
        let end = match to {
            Dir::Up => (0, room.recursive[0].len() / 2),
            Dir::Down => (room.recursive.len() - 1, room.recursive[0].len() / 2),
            Dir::Left => (room.recursive.len() / 2, 0),
            Dir::Right => (room.recursive.len() / 2, room.recursive[0].len() - 1),
        };
        let shortest_path = shortest_path(start, from, end, to, &room.recursive, &costs);
        output[from as usize][to as usize] = shortest_path;
    }
    output
}

fn part_1(input: &str) -> Option<impl std::string::ToString> {
    let rooms = input
        .split("\n\n\n")
        .map(Room::from_str)
        .map(|room| (room.name, room))
        .collect::<HashMap<_, _>>();
    let paths = shortest_paths('T', &rooms, 9);
    (paths[Dir::Left as usize][Dir::Right as usize] - 1).into()
}

fn part_2(_input: &str) -> Option<impl std::string::ToString> {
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
