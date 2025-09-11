use crate::solver::Solver;

#[derive(Default)]
pub struct Day24Solver {
    components: Vec<(u64, u64)>,
}

fn find_best_strength(last_port: u64, remaining_components: Vec<(u64, u64)>) -> u64 {
    let mut best_strength = 0;
    for (i, (left, right)) in remaining_components.iter().enumerate() {
        if *left != last_port && *right != last_port {
            continue;
        }
        let other_port = if *left == last_port { *right } else { *left };
        let mut rest_components = remaining_components.clone();
        rest_components.remove(i);
        best_strength = std::cmp::max(
            best_strength,
            find_best_strength(other_port, rest_components) + *left + *right,
        );
    }
    best_strength
}

fn find_best_strength_length(last_port: u64, remaining_components: Vec<(u64, u64)>) -> (u64, u64) {
    let mut best_strength_length = (0, 0);
    for (i, (left, right)) in remaining_components.iter().enumerate() {
        if *left != last_port && *right != last_port {
            continue;
        }
        let other_port = if *left == last_port { *right } else { *left };
        let mut rest_components = remaining_components.clone();
        rest_components.remove(i);
        let next_bridge = find_best_strength_length(other_port, rest_components);
        best_strength_length = std::cmp::max(
            best_strength_length,
            (next_bridge.0 + 1, next_bridge.1 + *left + *right),
        );
    }
    best_strength_length
}

impl Solver for Day24Solver {
    fn presolve(&mut self, input: String) {
        self.components = input
            .lines()
            .map(|line| {
                let (left, right) = line.split_once("/").unwrap();
                (left.parse().unwrap(), right.parse().unwrap())
            })
            .collect();
    }
    fn solve_part_one(&mut self) -> String {
        find_best_strength(0, self.components.clone()).to_string()
    }
    fn solve_part_two(&mut self) -> String {
        find_best_strength_length(0, self.components.clone())
            .1
            .to_string()
    }
}

pub fn solver() -> Day24Solver {
    Day24Solver::default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use test_log::test;

    #[test]
    fn test_part_one() {
        let mut s = solver();
        s.presolve(
            "0/2
2/2
2/3
3/4
3/5
0/1
10/1
9/10
"
            .to_string(),
        );
        assert_eq!("31", s.solve_part_one());
    }
}
