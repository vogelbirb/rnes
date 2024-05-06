use bitflags::bitflags;

use crate::{config_modes, instruction::AddressingMode};

bitflags! {
    #[derive(Debug)]
    pub struct Status: u8 {
        /// Carry Flag
        const C = 0b00000001;
        /// Zero Flag
        const Z = 0b00000010;
        /// Interrupt Disable
        const I = 0b00000100;
        /// Decimal Mode
        const D = 0b00001000;
        /// Break Command
        const B = 0b00010000;
        const _ = 0b00100000;
        /// Overflow Flag
        const V = 0b01000000;
        /// Negative Flag
        const N = 0b10000000;
    }
}

#[derive(Debug)]
pub struct Cpu {
    /// The amount of cycles ran
    pub cycles: usize,
    /// PC
    pub program_counter: u16,
    /// SP
    pub sp: u8,
    /// A
    pub acc: u8,
    /// Index Register X
    pub x: u8,
    /// Index Register Y
    pub y: u8,
    /// Processor Status (P)
    pub status: Status,
    /// TODO: Write doc comment
    pub memory: [u8; 0x10000],
}

impl Cpu {
    // https://www.nesdev.org/wiki/CPU_power_up_state
    pub fn startup() -> Cpu {
        let mut status = Status::empty();
        status.toggle(Status::I);

        // TODO: Actually startup memory correctly, especially when the PPU comes into play
        let memory = [0; 0x10000];

        #[allow(unreachable_code)]
        Cpu {
            cycles: 0,
            program_counter: 0,
            sp: 0xFD,
            acc: 0,
            x: 0,
            y: 0,
            status,
            memory,
        }
    }
    // https://www.nesdev.org/wiki/CPU_power_up_state
    pub fn reset(self) -> Cpu {
        todo!()
    }

    pub fn get_data(&mut self, mode: AddressingMode, page_crossing: bool) -> u8 {
        match mode {
            AddressingMode::Accumulator => self.acc,
            AddressingMode::Immediate { val } => val,
            mode @ AddressingMode::ZeroPage { .. } => {
                self.memory[self.get_data_addr(mode, page_crossing)]
            }

            mode @ AddressingMode::ZeroPageX { .. } => {
                self.memory[self.get_data_addr(mode, page_crossing)]
            }
            mode @ AddressingMode::ZeroPageY { .. } => {
                self.memory[self.get_data_addr(mode, page_crossing)]
            }
            mode @ AddressingMode::Absolute { .. } => {
                self.memory[self.get_data_addr(mode, page_crossing)]
            }
            mode @ AddressingMode::AbsoluteX { .. } => {
                self.memory[self.get_data_addr(mode, page_crossing)]
            }
            mode @ AddressingMode::AbsoluteY { .. } => {
                self.memory[self.get_data_addr(mode, page_crossing)]
            }
            mode @ AddressingMode::Indirect { .. } => {
                self.memory[self.get_data_addr(mode, page_crossing)]
            }
            mode @ AddressingMode::IndirectX { .. } => {
                self.memory[self.get_data_addr(mode, page_crossing)]
            }
            mode @ AddressingMode::IndirectY { .. } => {
                self.memory[self.get_data_addr(mode, page_crossing)]
            }
            mode => panic!("get_data_addr called on invalid AddressingMode: {mode:?}"),
        }
    }

    pub fn get_data_addr(&mut self, mode: AddressingMode, page_crossing: bool) -> usize {
        match mode {
            AddressingMode::ZeroPage { addr } => addr as usize,
            AddressingMode::ZeroPageX { addr } => self.x.wrapping_add(addr) as usize,
            AddressingMode::ZeroPageY { addr } => self.y.wrapping_add(addr) as usize,
            AddressingMode::Absolute { addr } => addr as usize,
            AddressingMode::AbsoluteX { addr } => {
                let result = (addr + self.x as u16) as usize;
                if page_crossing && result & 0xF0 != addr as usize & 0xF0 {
                    self.cycles += 1;
                }
                result
            }
            AddressingMode::AbsoluteY { addr } => {
                let result = (addr + self.y as u16) as usize;
                if page_crossing && result & 0xF0 != addr as usize & 0xF0 {
                    self.cycles += 1;
                }
                result
            }
            AddressingMode::Indirect { addr_lsb } => {
                let addr_lsb = addr_lsb as usize;
                u16::from_le_bytes(self.memory[addr_lsb..addr_lsb + 1].try_into().unwrap()) as usize
            }
            AddressingMode::IndirectX { addr_lsb } => {
                let addr_lsb = addr_lsb as usize;
                let addr =
                    u16::from_le_bytes(self.memory[addr_lsb..addr_lsb + 1].try_into().unwrap())
                        as usize;
                let result = addr + self.x as usize;
                if page_crossing && result & 0xF0 != addr & 0xF0 {
                    self.cycles += 1;
                }
                result
            }
            AddressingMode::IndirectY { addr_lsb } => {
                let addr_lsb = addr_lsb as usize;
                let addr =
                    u16::from_le_bytes(self.memory[addr_lsb..addr_lsb + 1].try_into().unwrap())
                        as usize;
                let result = addr + self.x as usize;
                if page_crossing && result & 0xF0 != addr & 0xF0 {
                    self.cycles += 1;
                }
                result
            }
            mode => panic!("get_data_addr called on invalid AddressingMode: {mode:?}"),
        }
    }

    pub fn write_io_regs(&mut self) {
        // Reads input, etc.
        // Needs sdl2
        todo!()
    }

    /// Writes a byte to memory, mirroring if nesscessary.
    pub fn write_byte_to_mem(&mut self, byte: u8, index: usize) {
        self.memory[index] = byte;
        match index {
            0x0000..=0x07FF => {
                self.memory[index + 0x0800] = byte;
                self.memory[index + 0x1000] = byte;
                self.memory[index + 0x1800] = byte;
            }
            0x2000..=0x2007 => {
                // Copies to $2008, repeating every 8 bits (1023 times)
                for i in 0..=1022 {
                    self.memory[index - 0x2000 + 8 * i];
                }
            }
            _ => {}
        }
    }
    pub fn write_to_mem(&mut self, bytes: &[u8], index: usize) {
        for byte in bytes {
            self.write_byte_to_mem(*byte, index)
        }
    }

    pub fn load_bank(&mut self, bank1: &[u8; 16384], bank2: Option<&[u8; 16384]>) {
        if let Some(bank2) = bank2 {
            self.write_to_mem(bank1, 0x8000);
            self.write_to_mem(bank2, 0xC000);
        } else {
            self.write_to_mem(bank1, 0x8000);
            self.write_to_mem(bank1, 0xC000);
        }
    }

    pub fn lda(&mut self, mode: AddressingMode) {
        config_modes! {
            mode, pc, &mut self.cycles;
            Immediate(2),
            ZeroPage(3),
            ZeroPageX(4),
            Absolute(4),
            AbsoluteX(4, true),
            AbsoluteY(4, true),
            IndirectX(6),
            IndirectY(5, true),
        }

        let val = self.get_data(mode, pc);

        self.acc = val;
        self.status.set(Status::Z, self.acc == 0);
        self.status.set(Status::N, self.acc & (1 << 7) != 0);
    }

    pub fn ldx(&mut self, mode: AddressingMode) {
        config_modes! {
            mode, pc, &mut self.cycles;
            Immediate(2),
            ZeroPage(3),
            ZeroPageY(4),
            Absolute(4),
            AbsoluteY(4, true),
        }

        let val = self.get_data(mode, pc);

        self.x = val;
        self.status.set(Status::Z, self.x == 0);
        self.status.set(Status::N, self.x & (1 << 7) != 0);
    }
}
