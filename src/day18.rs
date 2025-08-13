use std::collections::VecDeque;

use log::debug;

use crate::solver::Solver;

#[derive(Copy, Clone, Debug, PartialEq)]
enum Operand {
    Register(u32),
    Immediate(i64),
}

#[derive(Copy, Clone, Debug, PartialEq)]
enum Instruction {
    Snd(Operand),
    Set(Operand, Operand),
    Add(Operand, Operand),
    Mul(Operand, Operand),
    Mod(Operand, Operand),
    Rcv(Operand),
    Jgz(Operand, Operand),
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

fn solve_day18(input: &str) -> String {
    let instructions = parse_instructions(input);
    let mut state = State {
        pc: 0,
        registers: vec![0; 26],
    };
    let mut last_sound = 0;
    let mut first_recovered: Option<i64> = None;
    loop {
        debug!("pc: {0} registers[0]: {1}", state.pc, state.registers[0]);
        if state.pc < 0 || state.pc as usize >= instructions.len() {
            break;
        }
        let instruction = instructions[state.pc as usize];
        match instruction {
            Instruction::Snd(freq) => {
                last_sound = compute_operand(freq, &state);
            }
            Instruction::Set(reg, val) => {
                set_register(reg, compute_operand(val, &state), &mut state);
            }
            Instruction::Add(reg, val) => {
                set_register(
                    reg,
                    compute_operand(reg, &state) + compute_operand(val, &state),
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
            Instruction::Mod(reg, val) => {
                set_register(
                    reg,
                    compute_operand(reg, &state) % compute_operand(val, &state),
                    &mut state,
                );
            }
            Instruction::Rcv(val) => {
                if compute_operand(val, &state) != 0 && None == first_recovered {
                    first_recovered = Some(last_sound);
                    break;
                }
            }
            Instruction::Jgz(val, offset) => {
                if compute_operand(val, &state) > 0 {
                    state.pc += compute_operand(offset, &state) - 1;
                }
            }
        }
        state.pc += 1;
    }
    first_recovered.unwrap().to_string()
}

fn solve_day18b(input: &str) -> String {
    let instructions = parse_instructions(input);
    let mut state0 = State {
        pc: 0,
        registers: vec![0; 26],
    };
    let mut state1 = State {
        pc: 0,
        registers: vec![0; 26],
    };
    state1.registers[15] = 1;
    let mut send_queue_0 = VecDeque::new();
    let mut send_queue_1 = VecDeque::new();
    let mut blocked_0 = false;
    let mut blocked_1 = false;
    let mut send_counter: i64 = 0;
    loop {
        if !send_queue_0.is_empty() {
            blocked_1 = false;
        }
        if !send_queue_1.is_empty() {
            blocked_0 = false;
        }
        if blocked_0 && blocked_1 {
            break;
        }
        let is_pid1 = blocked_0;
        let mut state = if blocked_0 { &mut state1 } else { &mut state0 };
        let (mut send_queue, mut recv_queue) = (&mut send_queue_0, &mut send_queue_1);
        if blocked_0 {
            (send_queue, recv_queue) = (recv_queue, send_queue);
        }
        let set_blocked = if blocked_0 {
            &mut blocked_1
        } else {
            &mut blocked_0
        };
        if state.pc < 0 || state.pc as usize >= instructions.len() {
            break;
        }
        let instruction = instructions[state.pc as usize];
        match instruction {
            Instruction::Snd(val) => {
                send_queue.push_back(compute_operand(val, &state));
                debug!("{is_pid1} >>> {0}", send_queue.back().unwrap());
                if is_pid1 {
                    send_counter += 1;
                }
            }
            Instruction::Set(reg, val) => {
                set_register(reg, compute_operand(val, &state), &mut state);
            }
            Instruction::Add(reg, val) => {
                set_register(
                    reg,
                    compute_operand(reg, &state) + compute_operand(val, &state),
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
            Instruction::Mod(reg, val) => {
                set_register(
                    reg,
                    compute_operand(reg, &state) % compute_operand(val, &state),
                    &mut state,
                );
            }
            Instruction::Rcv(reg) => match recv_queue.pop_front() {
                None => {
                    *set_blocked = true;
                    state.pc -= 1;
                }
                Some(val) => {
                    set_register(reg, val, &mut state);
                }
            },
            Instruction::Jgz(val, offset) => {
                if compute_operand(val, &state) > 0 {
                    state.pc += compute_operand(offset, &state) - 1;
                }
            }
        }
        state.pc += 1;
    }
    send_counter.to_string()
}

#[derive(Default)]
pub struct Day18Solver {
    input: String,
}

impl Solver for Day18Solver {
    fn presolve(&mut self, input: String) {
        self.input = input;
    }

    fn solve_part_one(&mut self) -> String {
        solve_day18(self.input.as_str())
    }

    fn solve_part_two(&mut self) -> String {
        solve_day18b(self.input.as_str())
    }
}

pub fn solver() -> Day18Solver {
    Day18Solver::default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use test_log::test;

    #[test]
    fn parse_instructions_test() {
        assert_eq!(
            vec![Instruction::Snd(Operand::Register(0))],
            parse_instructions("snd a")
        );
        assert_eq!(
            vec![Instruction::Snd(Operand::Register(25))],
            parse_instructions("snd z")
        );
        assert_eq!(
            vec![Instruction::Snd(Operand::Immediate(1))],
            parse_instructions("snd 1")
        );
        assert_eq!(
            vec![Instruction::Snd(Operand::Immediate(-1))],
            parse_instructions("snd -1")
        );
        assert_eq!(
            vec![Instruction::Rcv(Operand::Register(0))],
            parse_instructions("rcv a")
        );
        assert_eq!(
            vec![Instruction::Rcv(Operand::Immediate(1))],
            parse_instructions("rcv 1")
        );
        assert_eq!(
            vec![Instruction::Set(Operand::Register(1), Operand::Register(0))],
            parse_instructions("set b a")
        );
        assert_eq!(
            vec![Instruction::Set(
                Operand::Register(1),
                Operand::Immediate(1)
            )],
            parse_instructions("set b 1")
        );
        assert_eq!(
            vec![Instruction::Add(Operand::Register(1), Operand::Register(0))],
            parse_instructions("add b a")
        );
        assert_eq!(
            vec![Instruction::Add(
                Operand::Register(1),
                Operand::Immediate(1)
            )],
            parse_instructions("add b 1")
        );
        assert_eq!(
            vec![Instruction::Mul(Operand::Register(1), Operand::Register(0))],
            parse_instructions("mul b a")
        );
        assert_eq!(
            vec![Instruction::Mul(
                Operand::Register(1),
                Operand::Immediate(1)
            )],
            parse_instructions("mul b 1")
        );
        assert_eq!(
            vec![Instruction::Mod(Operand::Register(1), Operand::Register(0))],
            parse_instructions("mod b a")
        );
        assert_eq!(
            vec![Instruction::Mod(
                Operand::Register(1),
                Operand::Immediate(1)
            )],
            parse_instructions("mod b 1")
        );
        assert_eq!(
            vec![Instruction::Jgz(Operand::Register(1), Operand::Register(0))],
            parse_instructions("jgz b a")
        );
        assert_eq!(
            vec![Instruction::Jgz(
                Operand::Register(1),
                Operand::Immediate(1)
            )],
            parse_instructions("jgz b 1")
        );
        assert_eq!(
            vec![
                Instruction::Snd(Operand::Register(0)),
                Instruction::Snd(Operand::Register(1)),
                Instruction::Snd(Operand::Register(2)),
                Instruction::Snd(Operand::Register(3)),
                Instruction::Snd(Operand::Register(4)),
            ],
            parse_instructions("snd a\nsnd b\nsnd c\nsnd d\nsnd e\n")
        );
    }

    #[test]
    fn provided_example() {
        let example = "set a 1
add a 2
mul a a
mod a 5
snd a
set a 0
rcv a
jgz a -1
set a 1
jgz a -2
";
        assert_eq!(solve_day18(example), "4");
    }

    #[test]
    fn real_input() {
        let example = "set i 31
set a 1
mul p 17
jgz p p
mul a 2
add i -1
jgz i -2
add a -1
set i 127
set p 952
mul p 8505
mod p a
mul p 129749
add p 12345
mod p a
set b p
mod b 10000
snd b
add i -1
jgz i -9
jgz a 3
rcv b
jgz b -1
set f 0
set i 126
rcv a
rcv b
set p a
mul p -1
add p b
jgz p 4
snd a
set a b
jgz 1 3
snd b
set f 1
add i -1
jgz i -11
snd a
jgz f -16
jgz a -19
";
        assert_eq!(solve_day18(example), "4601");
        assert_eq!(solve_day18b(example), "6858");
    }
}
