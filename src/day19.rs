use std::fmt;

use log::debug;

use crate::solver::Solver;

#[derive(Debug)]
pub struct Error {
    msg: String,
}

impl Error {
    fn new(msg: &str) -> Error {
        Error {
            msg: msg.to_string(),
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "error: {0}", self.msg) // TODO
    }
}

impl std::error::Error for Error {}

fn solve(input: &str) -> Result<String, Error> {
    debug!("solving day 19");
    let data: Vec<Vec<char>> = input
        .split("\n")
        .map(|line| line.chars().collect())
        .collect();
    // Find the initial position: (0, x) where x is the position of the '|'
    // char in the first line.
    let mut x: usize = data[0]
        .iter()
        .position(|ch| *ch == '|')
        .ok_or(Error::new("starting position not found"))?;
    let mut y: usize = 0;
    // Initial direction is downwards.
    let dirs: [(isize, isize); 4] = [(0, 1), (-1, 0), (0, -1), (1, 0)];
    let mut dir = 0;
    let mut result = String::new();
    loop {
        // Try the next position along the direction.
        let nx = x.checked_add_signed(dirs[dir].0);
        let ny = y.checked_add_signed(dirs[dir].1);
        if nx == None || ny == None {
            break;
        }
        let nx = nx.unwrap();
        let ny = ny.unwrap();
        if ny as usize >= data.len() || nx as usize >= data[0].len() {
            // We've reached the border of the map.
            break;
        }
        let sym = data[ny][nx];
        debug!("{nx}, {ny} {sym}");
        match sym {
            '-' | '|' => {}
            '+' => {
                // Plus is always a corner. Find an orthogonal direction to
                // turn into.
                for (ndir, (ndir_dx, ndir_dy)) in dirs.iter().enumerate() {
                    // Skip current direction and reversal.
                    if (dir % 2) == (ndir % 2) {
                        continue;
                    }
                    let nnx = nx.checked_add_signed(*ndir_dx);
                    let nny = ny.checked_add_signed(*ndir_dy);
                    if nnx == None || nny == None {
                        continue;
                    }
                    let nnx = nnx.unwrap();
                    let nny = nny.unwrap();
                    if nny as usize >= data.len() || nnx as usize >= data[0].len() {
                        continue;
                    }
                    if data[nny][nnx] == ' ' {
                        continue;
                    }
                    dir = ndir;
                    break;
                }
            }
            ' ' => {
                break;
            }
            letter => result.push(letter),
        }
        (x, y) = (nx, ny);
    }
    Ok(result)
}

fn solve_b(input: &str) -> Result<String, Error> {
    debug!("solving day 19 part 2");
    let data: Vec<Vec<char>> = input
        .split("\n")
        .map(|line| line.chars().collect())
        .collect();
    // Find the initial position: (0, x) where x is the position of the '|'
    // char in the first line.
    let mut x: usize = data[0]
        .iter()
        .position(|ch| *ch == '|')
        .ok_or(Error::new("starting position not found"))?;
    let mut y: usize = 0;
    // Initial direction is downwards.
    let dirs: [(isize, isize); 4] = [(0, 1), (-1, 0), (0, -1), (1, 0)];
    let mut dir = 0;
    let mut result = String::new();
    let mut steps = 0;
    loop {
        steps += 1;
        // Try the next position along the direction.
        let nx = x.checked_add_signed(dirs[dir].0);
        let ny = y.checked_add_signed(dirs[dir].1);
        if nx == None || ny == None {
            break;
        }
        let nx = nx.unwrap();
        let ny = ny.unwrap();
        if ny as usize >= data.len() || nx as usize >= data[0].len() {
            // We've reached the border of the map.
            break;
        }
        let sym = data[ny][nx];
        debug!("{nx}, {ny} {sym}");
        match sym {
            '-' | '|' => {}
            '+' => {
                // Plus is always a corner. Find an orthogonal direction to
                // turn into.
                for (ndir, (ndir_dx, ndir_dy)) in dirs.iter().enumerate() {
                    // Skip current direction and reversal.
                    if (dir % 2) == (ndir % 2) {
                        continue;
                    }
                    let nnx = nx.checked_add_signed(*ndir_dx);
                    let nny = ny.checked_add_signed(*ndir_dy);
                    if nnx == None || nny == None {
                        continue;
                    }
                    let nnx = nnx.unwrap();
                    let nny = nny.unwrap();
                    if nny as usize >= data.len() || nnx as usize >= data[0].len() {
                        continue;
                    }
                    if data[nny][nnx] == ' ' {
                        continue;
                    }
                    dir = ndir;
                    break;
                }
            }
            ' ' => {
                break;
            }
            letter => result.push(letter),
        }
        (x, y) = (nx, ny);
    }
    Ok(steps.to_string())
}

#[derive(Default)]
pub struct Day19Solver {
    input: String,
}

impl Solver for Day19Solver {
    fn presolve(&mut self, input: String) {
        self.input = input;
    }

    fn solve_part_one(&mut self) -> String {
        solve(self.input.as_str()).unwrap()
    }

    fn solve_part_two(&mut self) -> String {
        solve_b(self.input.as_str()).unwrap()
    }
}

pub fn solver() -> Day19Solver {
    Day19Solver::default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use test_log::test;

    #[test]
    fn provided_example() -> Result<(), Error> {
        let example = "     |          
     |  +--+    
     A  |  C    
 F---|----E|--+ 
     |  |  |  D 
     +B-+  +--+";
        assert_eq!(solve(example)?, "ABCDEF");
        assert_eq!(solve_b(example)?, "38");
        Ok(())
    }
}
