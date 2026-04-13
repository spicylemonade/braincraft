use std::path::Path;

use anyhow::{Context, Result, bail};

use crate::protocol::DEFAULT_TAPE_SIZE;

pub struct BrainfuckVm {
    code: Vec<u8>,
    jump_table: Vec<usize>,
    cells: Vec<u8>,
    ptr: usize,
    ip: usize,
    halted: bool,
}

impl BrainfuckVm {
    pub fn new(source: &str) -> Result<Self> {
        let code: Vec<u8> = source
            .bytes()
            .filter(|byte| matches!(byte, b'>' | b'<' | b'+' | b'-' | b'.' | b',' | b'[' | b']'))
            .collect();
        let jump_table = build_jump_table(&code)?;
        Ok(Self {
            code,
            jump_table,
            cells: vec![0; DEFAULT_TAPE_SIZE],
            ptr: 0,
            ip: 0,
            halted: false,
        })
    }

    pub fn from_path(path: &Path) -> Result<Self> {
        let source = std::fs::read_to_string(path)
            .with_context(|| format!("failed to read Brainfuck source from {}", path.display()))?;
        Self::new(&source)
    }

    pub fn halted(&self) -> bool {
        self.halted
    }

    pub fn get_cell(&self, addr: usize) -> u8 {
        self.cells.get(addr).copied().unwrap_or(0)
    }

    pub fn set_cell(&mut self, addr: usize, value: u8) {
        self.ensure_capacity(addr);
        self.cells[addr] = value;
    }

    pub fn snapshot(&self, start: usize, length: usize) -> Vec<u8> {
        let mut snapshot = vec![0; length];
        let end = start.saturating_add(length);
        let available_end = end.min(self.cells.len());
        if available_end > start {
            let slice_len = available_end - start;
            snapshot[..slice_len].copy_from_slice(&self.cells[start..available_end]);
        }
        snapshot
    }

    pub fn step(&mut self) -> Result<()> {
        if self.halted {
            return Ok(());
        }

        if self.ip >= self.code.len() {
            self.halted = true;
            return Ok(());
        }

        match self.code[self.ip] {
            b'>' => {
                self.ptr += 1;
                self.ensure_capacity(self.ptr);
            }
            b'<' => {
                if self.ptr == 0 {
                    bail!("Brainfuck pointer moved before cell zero");
                }
                self.ptr -= 1;
            }
            b'+' => {
                self.ensure_capacity(self.ptr);
                self.cells[self.ptr] = self.cells[self.ptr].wrapping_add(1);
            }
            b'-' => {
                self.ensure_capacity(self.ptr);
                self.cells[self.ptr] = self.cells[self.ptr].wrapping_sub(1);
            }
            b'.' => {}
            b',' => {
                self.ensure_capacity(self.ptr);
                self.cells[self.ptr] = 0;
            }
            b'[' => {
                self.ensure_capacity(self.ptr);
                if self.cells[self.ptr] == 0 {
                    self.ip = self.jump_table[self.ip];
                }
            }
            b']' => {
                self.ensure_capacity(self.ptr);
                if self.cells[self.ptr] != 0 {
                    self.ip = self.jump_table[self.ip];
                }
            }
            _ => unreachable!("invalid opcode filtered during parsing"),
        }

        self.ip += 1;
        if self.ip >= self.code.len() {
            self.halted = true;
        }
        Ok(())
    }

    pub fn run_until<F>(&mut self, mut predicate: F, max_steps: usize) -> Result<usize>
    where
        F: FnMut(&Self) -> bool,
    {
        let mut steps = 0usize;
        while !self.halted && !predicate(self) {
            self.step()?;
            steps += 1;
            if steps >= max_steps {
                bail!("Brainfuck VM exceeded step budget of {max_steps}");
            }
        }
        Ok(steps)
    }

    fn ensure_capacity(&mut self, addr: usize) {
        if addr >= self.cells.len() {
            self.cells.resize(addr + 1, 0);
        }
    }
}

fn build_jump_table(code: &[u8]) -> Result<Vec<usize>> {
    let mut stack = Vec::new();
    let mut jump_table = vec![0; code.len()];

    for (index, opcode) in code.iter().enumerate() {
        match opcode {
            b'[' => stack.push(index),
            b']' => {
                let Some(left) = stack.pop() else {
                    bail!("unmatched closing bracket in Brainfuck source");
                };
                jump_table[left] = index;
                jump_table[index] = left;
            }
            _ => {}
        }
    }

    if !stack.is_empty() {
        bail!("unmatched opening bracket in Brainfuck source");
    }

    Ok(jump_table)
}

#[cfg(test)]
mod tests {
    use anyhow::Result;

    use super::BrainfuckVm;

    #[test]
    fn rejects_unmatched_brackets() {
        assert!(BrainfuckVm::new("[[]").is_err());
        assert!(BrainfuckVm::new("[]]").is_err());
    }

    #[test]
    fn runs_basic_program() -> Result<()> {
        let mut vm = BrainfuckVm::new("+++[>++<-]")?;
        vm.run_until(|state| state.halted(), 10_000)?;
        assert_eq!(vm.get_cell(0), 0);
        assert_eq!(vm.get_cell(1), 6);
        Ok(())
    }
}
