use std::collections::{HashMap, HashSet};

use regex::Regex;

use crate::solver::Solver;

enum Movement {
    Left,
    Right,
}

#[derive(Default)]
pub struct Day25Solver {
    initial_state: String,
    checksum_after_steps: usize,
    state_map: HashMap<(u8, String), (u8, String, Movement)>,
}

impl Solver for Day25Solver {
    fn presolve(&mut self, input: String) {
        let mut block_iter = input.split("\n\n");
        let header = block_iter.next().unwrap();
        let header_re = Regex::new(
            r"Begin in state ([^.]+)[.]\nPerform a diagnostic checksum after (\d+) steps.",
        )
        .unwrap();
        let (_, [initial_state_str, checksum_after_str]) =
            header_re.captures(header).unwrap().extract();
        self.initial_state = initial_state_str.to_string();
        self.checksum_after_steps = checksum_after_str.parse().unwrap();
        let block_re = Regex::new(r"In state (\w+):\n.*current value is 0:\n.*Write the value (\d).\n.*Move one slot to the (right|left).\n.*Continue with state (\w+).\n.*current value is 1:\n.*Write the value (\d).\n.*Move one slot to the (right|left).\n.*Continue with state (\w+).").unwrap();
        for block in block_iter {
            let (
                _,
                [
                    state_from,
                    zero_write_value,
                    zero_move_to,
                    zero_state_to,
                    one_write_value,
                    one_move_to,
                    one_state_to,
                ],
            ) = block_re.captures(block).unwrap().extract();
            let zero_write_value = zero_write_value.parse::<u8>().unwrap();
            let one_write_value = one_write_value.parse::<u8>().unwrap();
            let zero_move_to = if zero_move_to == "left" {
                Movement::Left
            } else {
                Movement::Right
            };
            let one_move_to = if one_move_to == "left" {
                Movement::Left
            } else {
                Movement::Right
            };
            self.state_map.insert(
                (0, state_from.to_string()),
                (zero_write_value, zero_state_to.to_string(), zero_move_to),
            );
            self.state_map.insert(
                (1, state_from.to_string()),
                (one_write_value, one_state_to.to_string(), one_move_to),
            );
        }
    }
    fn solve_part_one(&mut self) -> String {
        let mut position = 0;
        let mut ones: HashSet<isize> = HashSet::new();
        let mut state = self.initial_state.clone();
        for _ in 0..self.checksum_after_steps {
            let value = if ones.contains(&position) { 1u8 } else { 0u8 };
            let (write_value, next_state, movement) = self.state_map.get(&(value, state)).unwrap();
            match write_value {
                0 => ones.remove(&position),
                1 => ones.insert(position),
                _ => unreachable!(),
            };
            match movement {
                Movement::Left => position -= 1,
                Movement::Right => position += 1,
            };
            state = next_state.clone();
        }
        ones.len().to_string()
    }
    fn solve_part_two(&mut self) -> String {
        unimplemented!();
    }
}

pub fn solver() -> Day25Solver {
    Day25Solver::default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use test_log::test;

    #[test]
    fn test_part_one() {
        let mut s = solver();
        s.presolve(
            "Begin in state A.
Perform a diagnostic checksum after 6 steps.

In state A:
  If the current value is 0:
    - Write the value 1.
    - Move one slot to the right.
    - Continue with state B.
  If the current value is 1:
    - Write the value 0.
    - Move one slot to the left.
    - Continue with state B.

In state B:
  If the current value is 0:
    - Write the value 1.
    - Move one slot to the left.
    - Continue with state A.
  If the current value is 1:
    - Write the value 1.
    - Move one slot to the right.
    - Continue with state A.
    "
            .to_string(),
        );
        assert_eq!("3", s.solve_part_one());
    }
}
