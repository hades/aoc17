use std::collections::{HashMap, HashSet};

use crate::solver::Solver;

#[derive(Default)]
pub struct Day22Solver {
    initial_infections: HashSet<(i64, i64)>,
    initial_position: (i64, i64),
}

enum State {
    Clean,
    Weakened,
    Infected,
    Flagged,
}

impl Solver for Day22Solver {
    fn presolve(&mut self, input: String) {
        self.initial_infections
            .extend(input.lines().enumerate().flat_map(|(i, line)| {
                line.chars()
                    .enumerate()
                    .filter(|(_, ch)| *ch == '#')
                    .map(move |(j, _)| (i as i64, j as i64))
            }));
        self.initial_position = (
            (input.lines().count() / 2).try_into().unwrap(),
            (input.lines().next().unwrap().chars().count() / 2)
                .try_into()
                .unwrap(),
        );
    }
    fn solve_part_one(&mut self) -> String {
        let directions = [(-1, 0), (0, 1), (1, 0), (0, -1)];
        let mut direction = 0;
        let mut new_infections = 0;
        let mut infections = self.initial_infections.clone();
        let (mut i, mut j) = self.initial_position;
        for _ in 0..10000 {
            if infections.contains(&(i, j)) {
                direction = (direction + 1) % 4;
                infections.remove(&(i, j));
            } else {
                direction = (direction + 3) % 4;
                infections.insert((i, j));
                new_infections += 1;
            }
            i += directions[direction].0;
            j += directions[direction].1;
        }
        new_infections.to_string()
    }
    fn solve_part_two(&mut self) -> String {
        let directions = [(-1, 0), (0, 1), (1, 0), (0, -1)];
        let mut direction = 0;
        let mut new_infections = 0;
        let mut map: HashMap<(i64, i64), State> = HashMap::new();
        self.initial_infections.iter().for_each(|(i, j)| {
            map.insert((*i, *j), State::Infected);
        });
        let (mut i, mut j) = self.initial_position;
        for _ in 0..10000000 {
            let state = map.entry((i, j)).or_insert(State::Clean);
            match *state {
                State::Clean => {
                    direction = (direction + 3) % 4;
                    *state = State::Weakened;
                }
                State::Weakened => {
                    *state = State::Infected;
                    new_infections += 1;
                }
                State::Infected => {
                    direction = (direction + 1) % 4;
                    *state = State::Flagged;
                }
                State::Flagged => {
                    direction = (direction + 2) % 4;
                    *state = State::Clean;
                }
            }
            i += directions[direction].0;
            j += directions[direction].1;
        }
        new_infections.to_string()
    }
}

pub fn solver() -> Day22Solver {
    Day22Solver::default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use test_log::test;

    #[test]
    fn test_part_one() {
        let mut s = solver();
        s.presolve(
            "..#
#..
...
"
            .to_string(),
        );
        assert_eq!("5587", s.solve_part_one());
    }

    #[test]
    fn test_part_two() {
        let mut s = solver();
        s.presolve(
            "..#
#..
...
"
            .to_string(),
        );
        assert_eq!("2511944", s.solve_part_two());
    }
}
