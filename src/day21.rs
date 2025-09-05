use std::collections::HashMap;

use array2d::Array2D;
use log::debug;

use crate::solver::Solver;

#[derive(Clone, Eq, Hash, PartialEq)]
struct Chunk {
    data: String,
}

impl Chunk {
    fn rotate_right(&mut self) {
        let as_chars: Vec<_> = self.data.chars().collect();
        if as_chars.len() == 4 {
            //  0 1 / 2 3   => 2 0 / 3 1
            self.data = String::from_iter([as_chars[2], as_chars[0], as_chars[3], as_chars[1]]);
        } else if as_chars.len() == 9 {
            //  0 1 2 / 3 4 5 / 6 7 8    =>  6 3 0 / 7 4 1 / 8 5 2
            self.data = String::from_iter([
                as_chars[6],
                as_chars[3],
                as_chars[0],
                as_chars[7],
                as_chars[4],
                as_chars[1],
                as_chars[8],
                as_chars[5],
                as_chars[2],
            ]);
        } else {
            panic!("unexpected size of chunk: {}", as_chars.len());
        }
    }

    fn flip(&mut self) {
        let as_chars: Vec<_> = self.data.chars().collect();
        if as_chars.len() == 4 {
            //  0 1 / 2 3   => 1 0 / 3 2
            self.data = String::from_iter([as_chars[1], as_chars[0], as_chars[3], as_chars[2]]);
        } else if as_chars.len() == 9 {
            //  0 1 2 / 3 4 5 / 6 7 8    =>  2 1 0 / 5 4 3 / 8 7 6
            self.data = String::from_iter([
                as_chars[2],
                as_chars[1],
                as_chars[0],
                as_chars[5],
                as_chars[4],
                as_chars[3],
                as_chars[8],
                as_chars[7],
                as_chars[6],
            ]);
        } else {
            panic!("unexpected size of chunk: {}", as_chars.len());
        }
    }

    fn make_all_rotations_and_flips(&self) -> Vec<Chunk> {
        let mut chunk = self.clone();
        let mut result = Vec::new();
        result.push(chunk.clone());
        chunk.rotate_right();
        result.push(chunk.clone());
        chunk.rotate_right();
        result.push(chunk.clone());
        chunk.rotate_right();
        result.push(chunk.clone());
        chunk.rotate_right();
        chunk.flip();
        result.push(chunk.clone());
        chunk.rotate_right();
        result.push(chunk.clone());
        chunk.rotate_right();
        result.push(chunk.clone());
        chunk.rotate_right();
        result.push(chunk.clone());
        result
    }

    fn from_array_at_2x2(array: &Array2D<char>, i: usize, j: usize) -> Self {
        Chunk {
            data: String::from_iter(&[
                array[(i, j)],
                array[(i, j + 1)],
                array[(i + 1, j)],
                array[(i + 1, j + 1)],
            ]),
        }
    }

    fn from_array_at_3x3(array: &Array2D<char>, i: usize, j: usize) -> Self {
        Chunk {
            data: String::from_iter(&[
                array[(i, j)],
                array[(i, j + 1)],
                array[(i, j + 2)],
                array[(i + 1, j)],
                array[(i + 1, j + 1)],
                array[(i + 1, j + 2)],
                array[(i + 2, j)],
                array[(i + 2, j + 1)],
                array[(i + 2, j + 2)],
            ]),
        }
    }

    fn write_to_array_at(&self, array: &mut Array2D<char>, i: usize, j: usize) {
        let chars: Vec<_> = self.data.chars().collect();
        if chars.len() == 9 {
            array[(i, j)] = chars[0];
            array[(i, j + 1)] = chars[1];
            array[(i, j + 2)] = chars[2];
            array[(i + 1, j)] = chars[3];
            array[(i + 1, j + 1)] = chars[4];
            array[(i + 1, j + 2)] = chars[5];
            array[(i + 2, j)] = chars[6];
            array[(i + 2, j + 1)] = chars[7];
            array[(i + 2, j + 2)] = chars[8];
        } else if chars.len() == 16 {
            array[(i, j)] = chars[0];
            array[(i, j + 1)] = chars[1];
            array[(i, j + 2)] = chars[2];
            array[(i, j + 3)] = chars[3];
            array[(i + 1, j)] = chars[4];
            array[(i + 1, j + 1)] = chars[5];
            array[(i + 1, j + 2)] = chars[6];
            array[(i + 1, j + 3)] = chars[7];
            array[(i + 2, j)] = chars[8];
            array[(i + 2, j + 1)] = chars[9];
            array[(i + 2, j + 2)] = chars[10];
            array[(i + 2, j + 3)] = chars[11];
            array[(i + 3, j)] = chars[12];
            array[(i + 3, j + 1)] = chars[13];
            array[(i + 3, j + 2)] = chars[14];
            array[(i + 3, j + 3)] = chars[15];
        }
    }
}

#[derive(Default)]
pub struct Day21Solver {
    rules: HashMap<Chunk, Chunk>,
    iteration_count: usize,
}

impl Day21Solver {
    fn compute(&self, iteration_count: usize) -> String {
        let mut grid =
            Array2D::from_row_major(&['.', '#', '.', '.', '.', '#', '#', '#', '#'], 3, 3).unwrap();
        for _ in 0..iteration_count {
            if grid.num_rows() % 2 == 0 {
                let cell_count = grid.num_rows() / 2;
                let mut next_grid = Array2D::filled_with('.', cell_count * 3, cell_count * 3);
                for i in 0..cell_count {
                    for j in 0..cell_count {
                        let from = Chunk::from_array_at_2x2(&grid, i * 2, j * 2);
                        let to = &self.rules[&from];
                        to.write_to_array_at(&mut next_grid, i * 3, j * 3);
                    }
                }
                grid = next_grid;
            } else {
                let cell_count = grid.num_rows() / 3;
                let mut next_grid = Array2D::filled_with('.', cell_count * 4, cell_count * 4);
                for i in 0..cell_count {
                    for j in 0..cell_count {
                        let from = Chunk::from_array_at_3x3(&grid, i * 3, j * 3);
                        let to = &self.rules[&from];
                        to.write_to_array_at(&mut next_grid, i * 4, j * 4);
                    }
                }
                grid = next_grid;
            }
        }
        grid.as_row_major()
            .into_iter()
            .filter(|&ch| ch == '#')
            .count()
            .to_string()
    }
}

impl Solver for Day21Solver {
    fn presolve(&mut self, input: String) {
        input.lines().for_each(|line| {
            let (from, to) = line.split_once(" => ").unwrap();
            let to = Chunk {
                data: String::from_iter(to.chars().filter(|&ch| ch != '/')),
            };
            for from in (Chunk {
                data: String::from_iter(from.chars().filter(|&ch| ch != '/')),
            })
            .make_all_rotations_and_flips()
            {
                self.rules.insert(from, to.clone());
            }
        });
        self.iteration_count = 5;
    }

    fn solve_part_one(&mut self) -> String {
        self.compute(self.iteration_count)
    }

    fn solve_part_two(&mut self) -> String {
        self.compute(18)
    }
}

pub fn solver() -> Day21Solver {
    Day21Solver::default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use test_log::test;

    #[test]
    fn test_part_1() {
        let mut s = solver();
        s.presolve(
            "../.# => ##./#../...
.#./..#/### => #..#/..../..../#..#
"
            .to_string(),
        );
        s.iteration_count = 2;
        assert_eq!("12", s.solve_part_one());
    }
}
