use good_lp::constraint;
use good_lp::{default_solver, variable, Expression, ProblemVariables};
use good_lp::{Solution, SolverModel};
use std::{collections::HashMap, convert::Infallible, path::Path, str::FromStr};
use tracing::info;

use crate::Answer;

type Coord = (i32, i32);

#[derive(Debug)]
struct Instruction {
    name: String,
    location: Location,
}

#[derive(Debug)]
enum Location {
    Exact(Coord),
    Relative(String, Coord),
    Between(String, String),
}

impl FromStr for Instruction {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if let Some((name, coord)) = s.split_once(" is at ") {
            let (x_str, y_str) = coord.split_once(',').unwrap();
            return Ok(Instruction {
                name: name.to_string(),
                location: Location::Exact((x_str.parse().unwrap(), y_str.parse().unwrap())),
            });
        }
        if let Some((name, between)) = s.split_once(" is between ") {
            let (name_a, name_b) = between.split_once(" and ").unwrap();
            return Ok(Instruction {
                name: name.to_string(),
                location: Location::Between(name_a.to_string(), name_b.to_string()),
            });
        }
        let (name, remain) = s.split_once(" is ").unwrap();
        let (coord, other) = remain.split_once(" from ").unwrap();
        let (dx_str, dy_str) = coord.split_once(',').unwrap();
        Ok(Instruction {
            name: name.to_string(),
            location: Location::Relative(
                other.to_string(),
                (dx_str.parse().unwrap(), dy_str.parse().unwrap()),
            ),
        })
    }
}

fn find(instructions: &[Instruction], name: &str) -> Coord {
    let mut problem_vars = ProblemVariables::new();
    let mut name_to_vars = HashMap::new();
    for instruction in instructions {
        let name = &instruction.name;
        let location = &instruction.location;
        name_to_vars.entry(name.to_string()).or_insert_with(|| {
            (
                problem_vars.add(variable().name(format!("{name}_x"))),
                problem_vars.add(variable().name(format!("{name}_y"))),
            )
        });
        match location {
            Location::Exact(_) => {}
            Location::Relative(other, _) => {
                name_to_vars.entry(other.to_string()).or_insert_with(|| {
                    (
                        problem_vars.add(variable().name(format!("{other}_x"))),
                        problem_vars.add(variable().name(format!("{other}_y"))),
                    )
                });
            }
            Location::Between(a, b) => {
                name_to_vars.entry(a.to_string()).or_insert_with(|| {
                    (
                        problem_vars.add(variable().name(format!("{a}_x"))),
                        problem_vars.add(variable().name(format!("{a}_y"))),
                    )
                });
                name_to_vars.entry(b.to_string()).or_insert_with(|| {
                    (
                        problem_vars.add(variable().name(format!("{b}_x"))),
                        problem_vars.add(variable().name(format!("{b}_y"))),
                    )
                });
            }
        }
    }
    let mut problem = problem_vars
        .minimise(Expression::from(0.0))
        .using(default_solver);
    for instruction in instructions {
        let name = &instruction.name;
        let location = &instruction.location;
        let (x, y) = name_to_vars.get(name).unwrap();
        match location {
            Location::Exact(c) => {
                problem = problem.with(constraint!(*x == c.0));
                problem = problem.with(constraint!(*y == c.1));
            }
            Location::Relative(other, c) => {
                let (other_x, other_y) = name_to_vars.get(other).unwrap();
                problem = problem.with(constraint!(*other_x + c.0 == *x));
                problem = problem.with(constraint!(*other_y + c.1 == *y));
            }
            Location::Between(a, b) => {
                let (a_x, a_y) = name_to_vars.get(a).unwrap();
                let (b_x, b_y) = name_to_vars.get(b).unwrap();
                problem = problem.with(constraint!((*a_x + *b_x) == *x * 2));
                problem = problem.with(constraint!((*a_y + *b_y) == *y * 2));
            }
        };
    }
    let solution = problem.solve().unwrap();
    let x_x = solution.value(name_to_vars.get(name).unwrap().0);
    let x_y = solution.value(name_to_vars.get(name).unwrap().1);
    (x_x as i32, x_y as i32)
}

fn part_1(input: &str) -> Option<impl std::string::ToString> {
    let instructions = input
        .lines()
        .map(str::parse)
        .map(Result::unwrap)
        .collect::<Vec<Instruction>>();
    let shovel_coord = find(&instructions, "SHOVEL");
    format!("{},{}", shovel_coord.0, shovel_coord.1).into()
}

fn part_2(input: &str) -> Option<impl std::string::ToString> {
    let instructions = input
        .lines()
        .map(str::parse)
        .map(Result::unwrap)
        .collect::<Vec<Instruction>>();
    let x_coord = find(&instructions, "X");
    format!("{},{}", x_coord.0, x_coord.1).into()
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
