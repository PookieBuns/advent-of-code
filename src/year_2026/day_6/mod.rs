use itertools::Itertools;
use std::{
    collections::{HashMap, HashSet, VecDeque},
    convert::Infallible,
    path::Path,
    str::FromStr,
};
use tracing::info;

use crate::Answer;

#[derive(Debug)]
struct Light {
    id: i32,
    connected_to: HashSet<i32>,
}

impl FromStr for Light {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (light, neighbors) = s.split_once('-').unwrap();
        Ok(Light {
            id: light.parse().unwrap(),
            connected_to: neighbors
                .split(',')
                .map(|neighbor| neighbor.parse().unwrap())
                .collect(),
        })
    }
}

fn part_1(input: &str) -> Option<impl std::string::ToString> {
    let mut adj = input.lines().map(str::parse).map(Result::unwrap).fold(
        HashMap::new(),
        |mut adj: HashMap<i32, HashSet<_>>, light: Light| {
            for n in light.connected_to {
                adj.entry(light.id).or_default().insert(n);
                adj.entry(n).or_default().insert(light.id);
            }
            adj
        },
    );
    while adj.len() > 1 {
        let to_remove = adj
            .iter()
            .filter_map(|(&k, v)| (v.len() < 4).then_some(k))
            .collect::<HashSet<_>>();
        adj.retain(|k, v| {
            if to_remove.contains(k) {
                false
            } else {
                v.retain(|x| !to_remove.contains(x));
                true
            }
        });
    }
    adj.into_keys().next().unwrap().into()
}

fn dist(adj: &HashMap<i32, HashSet<i32>>, from: i32, to: i32) -> i32 {
    let mut deq = VecDeque::new();
    let mut seen = HashSet::new();
    deq.push_back((0, from));
    while let Some((dist, cur)) = deq.pop_front() {
        if cur == to {
            return dist;
        }
        if !seen.insert(cur) {
            continue;
        }
        for n in adj.get(&cur).unwrap() {
            deq.push_back((dist + 1, *n));
        }
    }
    panic!("didn't find dist");
}

fn available_coords_d_away(coord: (i32, i32), d: i32) -> HashSet<(i32, i32)> {
    let mut coords = HashSet::new();
    for i in 0..=d {
        let j = d - i;
        coords.insert((coord.0 - i, coord.1 - j));
        coords.insert((coord.0 - i, coord.1 + j));
        coords.insert((coord.0 + i, coord.1 - j));
        coords.insert((coord.0 + i, coord.1 + j));
    }
    coords
}

fn find_corner(
    idx: usize,
    corners: &[(i32, HashSet<(i32, i32)>)],
    side_dist: i32,
) -> Option<(i32, (i32, i32))> {
    let (corner_id, possible_coords) = &corners[idx];
    for coord in possible_coords {
        if corners
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != idx)
            .all(|(_, (_, other_possible))| {
                [
                    (-1, 0),
                    (1, 0),
                    (0, -1),
                    (0, 1),
                    (-1, -1),
                    (-1, 1),
                    (1, -1),
                    (1, 1),
                ]
                .iter()
                .any(|(dx, dy)| {
                    let neighbor_coord = (coord.0 + side_dist * dx, coord.1 + side_dist * dy);
                    other_possible.contains(&neighbor_coord)
                })
            })
        {
            return Some((*corner_id, *coord));
        }
    }
    None
}

fn part_2(input: &str) -> Option<impl std::string::ToString> {
    let target = 2026;
    let c1 = (47, 30);
    let c2 = (29, 59);
    let c3 = (56, 35);
    let adj = input.lines().map(str::parse).map(Result::unwrap).fold(
        HashMap::new(),
        |mut adj: HashMap<i32, HashSet<_>>, light: Light| {
            for n in light.connected_to {
                adj.entry(light.id).or_default().insert(n);
                adj.entry(n).or_default().insert(light.id);
            }
            adj
        },
    );
    let corners = adj
        .iter()
        .filter_map(|(k, v)| (v.len() == 2).then_some(*k))
        .map(|corner_id| {
            let d1 = dist(&adj, 1, corner_id);
            let d2 = dist(&adj, 2, corner_id);
            let d3 = dist(&adj, 3, corner_id);
            let coords_1 = available_coords_d_away(c1, d1);
            let coords_2 = available_coords_d_away(c2, d2);
            let coords_3 = available_coords_d_away(c3, d3);
            (corner_id, &(&coords_1 & &coords_2) & &coords_3)
        })
        .collect::<Vec<_>>();
    let side_dist = corners
        .iter()
        .tuple_combinations()
        .map(|(c1, c2)| dist(&adj, c1.0, c2.0))
        .min()
        .unwrap();
    let d1 = dist(&adj, 1, target);
    let mut possible_coords = available_coords_d_away(c1, d1);
    let d2 = dist(&adj, 2, target);
    possible_coords = &possible_coords & &available_coords_d_away(c2, d2);
    let d3 = dist(&adj, 3, target);
    possible_coords = &possible_coords & &available_coords_d_away(c3, d3);
    for (idx, _) in corners.iter().enumerate() {
        if let Some((corner_id, corner_coord)) = find_corner(idx, &corners, side_dist) {
            let d_corner = dist(&adj, corner_id, target);
            possible_coords = &possible_coords & &available_coords_d_away(corner_coord, d_corner);
        }
    }
    assert_eq!(possible_coords.len(), 1);
    let coord = possible_coords.into_iter().next().unwrap();
    Some(format!("{},{}", coord.0, coord.1))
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
