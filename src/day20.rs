use std::collections::HashMap;

use log::debug;
use regex::Regex;

use crate::solver::Solver;

#[derive(Clone, Debug)]
struct Particle {
    p: (i64, i64, i64),
    v: (i64, i64, i64),
    a: (i64, i64, i64),
}

#[derive(Default)]
pub struct Day20Solver {
    particles: Vec<Particle>,
}

impl Solver for Day20Solver {
    fn presolve(&mut self, input: String) {
        let re = Regex::new(r"p=<([-0-9]+),([-0-9]+),([-0-9]+)>, v=<([-0-9]+),([-0-9]+),([-0-9]+)>, a=<([-0-9]+),([-0-9]+),([-0-9]+)>").unwrap();
        self.particles = input
            .lines()
            .map(|line| {
                let (_, [p1, p2, p3, v1, v2, v3, a1, a2, a3]) =
                    re.captures(line).unwrap().extract();
                Particle {
                    p: (
                        p1.parse().unwrap(),
                        p2.parse().unwrap(),
                        p3.parse().unwrap(),
                    ),
                    v: (
                        v1.parse().unwrap(),
                        v2.parse().unwrap(),
                        v3.parse().unwrap(),
                    ),
                    a: (
                        a1.parse().unwrap(),
                        a2.parse().unwrap(),
                        a3.parse().unwrap(),
                    ),
                }
            })
            .collect();
    }

    fn solve_part_one(&mut self) -> String {
        debug!("{}", self.particles.len());
        self.particles.iter().for_each(|p| debug!("{:?}", p));
        self.particles
            .iter()
            .enumerate()
            .min_by_key(|&(_, &ref p)| {
                (
                    p.a.0.abs() + p.a.1.abs() + p.a.2.abs(),
                    p.v.0.abs() + p.v.1.abs() + p.v.2.abs(),
                    p.p.0.abs() + p.p.1.abs() + p.p.2.abs(),
                )
            })
            .unwrap()
            .0
            .to_string()
    }

    fn solve_part_two(&mut self) -> String {
        for _ in 0..1_000_000 {
            let mut position_counts = HashMap::<(i64, i64, i64), usize>::new();
            for p in self.particles.iter_mut() {
                p.v.0 += p.a.0;
                p.v.1 += p.a.1;
                p.v.2 += p.a.2;
                p.p.0 += p.v.0;
                p.p.1 += p.v.1;
                p.p.2 += p.v.2;
                *position_counts.entry(p.p).or_insert(0) += 1;
            }
            let next_particles = self
                .particles
                .iter()
                .filter(|p| position_counts[&p.p] == 1)
                .map(|p| p.clone())
                .collect();
            self.particles = next_particles;
        }
        self.particles.len().to_string()
    }
}

pub fn solver() -> Day20Solver {
    Day20Solver::default()
}
