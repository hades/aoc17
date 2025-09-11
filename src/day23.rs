use std::collections::HashSet;

use primes::{PrimeSet, Sieve};

use crate::solver::Solver;

#[derive(Copy, Clone, Debug, PartialEq)]
enum Operand {
    Register(u32),
    Immediate(i64),
}

//     b = 93;
//     c = b;
//     if a == 0 {
//         goto label1;
//     }
//
//     b *= 100;
//     b += 100000;
//
//     //b = 109300
//     //c = 116300
//
//     c = b;
//     c += 17000;
//
// label1:
//     f = 1;
//     d = 2;
// label3:
//     e = 2;
// label2:
//     if d * e == b {
//         f = 0;
//     }
//     e += 1;
//     if e != b {
//         goto label2;
//     }
//     d += 1;
//     if d != b {
//         goto label3;
//     }
//     if f == 0 {
//         h += 1;
//     }
//     if (b == c) {
//         return;
//     }
//     b += 17;
//     goto label1;

#[derive(Copy, Clone, Debug, PartialEq)]
enum Instruction {
    Snd(Operand),
    Set(Operand, Operand),
    Add(Operand, Operand),
    Sub(Operand, Operand),
    Mul(Operand, Operand),
    Mod(Operand, Operand),
    Rcv(Operand),
    Jgz(Operand, Operand),
    Jnz(Operand, Operand),
}

struct State {
    pc: i64,
    registers: Vec<i64>,
}

fn parse_operand(operand: &str) -> Operand {
    match operand.parse::<i64>() {
        Err(_) => {
            let mut register_id: u32 = operand.chars().next().unwrap().into();
            register_id -= 97;
            Operand::Register(register_id)
        }
        Ok(value) => Operand::Immediate(value),
    }
}

fn parse_instructions(input: &str) -> Vec<Instruction> {
    input
        .split("\n")
        .filter_map(|line| {
            if line.len() == 0 {
                return None;
            }
            let mut split = line.split(' ');
            let op = split.next();
            match op {
                Some("snd") => Some(Instruction::Snd(parse_operand(split.next().unwrap()))),
                Some("set") => Some(Instruction::Set(
                    parse_operand(split.next().unwrap()),
                    parse_operand(split.next().unwrap()),
                )),
                Some("add") => Some(Instruction::Add(
                    parse_operand(split.next().unwrap()),
                    parse_operand(split.next().unwrap()),
                )),
                Some("sub") => Some(Instruction::Sub(
                    parse_operand(split.next().unwrap()),
                    parse_operand(split.next().unwrap()),
                )),
                Some("mul") => Some(Instruction::Mul(
                    parse_operand(split.next().unwrap()),
                    parse_operand(split.next().unwrap()),
                )),
                Some("mod") => Some(Instruction::Mod(
                    parse_operand(split.next().unwrap()),
                    parse_operand(split.next().unwrap()),
                )),
                Some("rcv") => Some(Instruction::Rcv(parse_operand(split.next().unwrap()))),
                Some("jgz") => Some(Instruction::Jgz(
                    parse_operand(split.next().unwrap()),
                    parse_operand(split.next().unwrap()),
                )),
                Some("jnz") => Some(Instruction::Jnz(
                    parse_operand(split.next().unwrap()),
                    parse_operand(split.next().unwrap()),
                )),
                Some(unknown_op) => {
                    panic!("unknown op {unknown_op}");
                }
                None => None,
            }
        })
        .collect()
}

fn compute_operand(operand: Operand, state: &State) -> i64 {
    match operand {
        Operand::Immediate(v) => v,
        Operand::Register(r) => state.registers[r as usize],
    }
}

fn set_register(register: Operand, val: i64, state: &mut State) {
    match register {
        Operand::Immediate(_) => panic!("tried to assign to an immediate value"),
        Operand::Register(r) => state.registers[r as usize] = val,
    }
}

fn solve_day23(input: &str) -> String {
    let instructions = parse_instructions(input);
    let mut state = State {
        pc: 0,
        registers: vec![0; 8],
    };
    let mut mults = 0;
    loop {
        if state.pc < 0 || state.pc as usize >= instructions.len() {
            break;
        }
        let instruction = instructions[state.pc as usize];
        match instruction {
            Instruction::Set(reg, val) => {
                set_register(reg, compute_operand(val, &state), &mut state);
            }
            Instruction::Sub(reg, val) => {
                set_register(
                    reg,
                    compute_operand(reg, &state) - compute_operand(val, &state),
                    &mut state,
                );
            }
            Instruction::Mul(reg, val) => {
                set_register(
                    reg,
                    compute_operand(reg, &state) * compute_operand(val, &state),
                    &mut state,
                );
                mults += 1;
            }
            Instruction::Jnz(val, offset) => {
                if compute_operand(val, &state) != 0 {
                    state.pc += compute_operand(offset, &state) - 1;
                }
            }
            _ => panic!("unexpected instruction"),
        }
        state.pc += 1;
    }
    mults.to_string()
}

fn solve_day23b(input: &str) -> String {
    let instructions = parse_instructions(input);
    let mut state = State {
        pc: 0,
        registers: vec![0; 8],
    };
    state.registers[0] = 1;
    for _ in 0..8 {
        if state.pc < 0 || state.pc as usize >= instructions.len() {
            break;
        }
        let instruction = instructions[state.pc as usize];
        match instruction {
            Instruction::Set(reg, val) => {
                set_register(reg, compute_operand(val, &state), &mut state);
            }
            Instruction::Sub(reg, val) => {
                set_register(
                    reg,
                    compute_operand(reg, &state) - compute_operand(val, &state),
                    &mut state,
                );
            }
            Instruction::Mul(reg, val) => {
                set_register(
                    reg,
                    compute_operand(reg, &state) * compute_operand(val, &state),
                    &mut state,
                );
            }
            Instruction::Jnz(val, offset) => {
                if compute_operand(val, &state) != 0 {
                    state.pc += compute_operand(offset, &state) - 1;
                }
            }
            _ => panic!("unexpected instruction"),
        }
        state.pc += 1;
    }
    let b = state.registers[1];
    let c = state.registers[2];
    let mut primes = HashSet::new();
    let mut sieve = Sieve::new();
    for next_prime in sieve.iter() {
        let next_prime = next_prime as i64;
        primes.insert(next_prime);
        if next_prime > c {
            break;
        }
    }
    let mut composites = 0;
    for x in (b..=c).step_by(17) {
        if !primes.contains(&x) {
            composites += 1;
        }
    }
    composites.to_string()
}

#[derive(Default)]
pub struct Day23Solver {
    input: String,
}

impl Solver for Day23Solver {
    fn presolve(&mut self, input: String) {
        self.input = input;
    }

    fn solve_part_one(&mut self) -> String {
        solve_day23(self.input.as_str())
    }

    fn solve_part_two(&mut self) -> String {
        solve_day23b(self.input.as_str())
    }
}

pub fn solver() -> Day23Solver {
    Day23Solver::default()
}
