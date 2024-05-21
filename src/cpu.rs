mod instruction;

use bitflags::bitflags;

use crate::{
    bus::Bus,
    cpu::instruction::{
        AddressingMode::{self, *},
        Instruction::{self, *},
    },
};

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
pub enum Cycle {
    Read,
    Write,
}

#[derive(Debug)]
pub enum Interrupt {
    Irq,
    Nmi,
}

#[derive(Debug)]
pub struct Cpu {
    /// The amount of cycles ran
    pub cycles: usize,
    /// Current cycle
    pub current_cycle: Option<Cycle>,
    /// PC
    pub pc: u16,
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
    /// Used to communicate with the NES's memory map
    pub bus: Bus,
    /// Which interrupt is currently pending to be polled
    pub pending_interrupt: Option<Interrupt>,
    /// Whether an IRQ interrupt was detected while polling
    irq_detected: bool,
    /// Whether an NMI interrupt was detected while polling
    nmi_detected: bool,
    // Stores which instruction is currently being processed
    instruction_reg: Option<Instruction>,
    // Stores the addressing mode of the current instruction for convinience
    addr_mode_reg: Option<AddressingMode>,
    // 6510 Instruction Timing: https://www.nesdev.org/6502_cpu.txt
    do_pipeline: bool,
}

impl Cpu {
    // https://www.nesdev.org/wiki/CPU_power_up_state
    /// Create a new instance of the CPU
    pub fn new() -> Cpu {
        #[allow(unreachable_code)]
        Cpu {
            cycles: 0,
            current_cycle: None,
            pc: 0,
            sp: 0,
            acc: 0,
            x: 0,
            y: 0,
            status: Status::empty(),
            bus: Bus::new(),
            pending_interrupt: None,
            irq_detected: false,
            nmi_detected: false,
            instruction_reg: None,
            addr_mode_reg: None,
            do_pipeline: false,
        }
    }

    // NOTE: Reset does not modify the stack, but does increment the stack pointer
    // #  address R/W description
    // --- ------- --- -----------------------------------------------
    // 1    PC     R  fetch opcode (and discard it - $00 (BRK) is forced into the opcode register instead)
    // 2    PC     R  read next instruction byte (actually the same as above, since PC increment is suppressed. Also discarded.)
    // 3  $0100,S  W  push PCH on stack, decrement S
    // 4  $0100,S  W  push PCL on stack, decrement S
    //*** At this point, the signal status determines which interrupt vector is used ***
    // 5  $0100,S  W  push P on stack (with B flag *clear*), decrement S
    // 6   A       R  fetch PCL (A = FFFE for IRQ, A = FFFA for NMI), set I flag
    // 7   A       R  fetch PCH (A = FFFF for IRQ, A = FFFB for NMI)
    pub fn reset(&mut self) {
        // TODO: Use read and write instead of manually setting bus values

        // Represents the fetching of the opcodes (which are ignored)
        self.bus.addr_bus = self.pc;
        self.bus.control_bus = Cycle::Read;
        for _ in 0..2 {
            self.start_cycle(); // Cycles 1 and 2
            self.end_cycle();
        }
        self.bus.addr_bus = 0x100;
        self.bus.control_bus = Cycle::Write;
        self.start_cycle(); // Cycle 3
        self.sp = self.sp.wrapping_sub(1);
        self.end_cycle();

        self.bus.addr_bus = 0x100;
        self.bus.control_bus = Cycle::Write;

        self.start_cycle(); // Cycle 4
        self.sp -= 1;
        self.end_cycle();

        self.start_cycle(); // Cycle 5
        self.sp -= 1;
        self.end_cycle();

        // Program Counter Low Byte
        self.bus.addr_bus = 0xFFFC;
        self.bus.control_bus = Cycle::Read;
        self.start_cycle(); // Cycle 6
        self.pc = self.bus.data_bus as u16;
        self.end_cycle();

        // Program Counter High Byte
        self.bus.addr_bus = 0xFFFD;
        self.bus.control_bus = Cycle::Read;
        self.start_cycle(); // Cycle 7
        self.pc += (self.bus.data_bus as u16) << 8;
        self.end_cycle();

        self.cycles -= 1;
    }

    /// Fetches the opcode, updating the instruction and addressing mode registers; reads the first operand
    pub fn fetch_opcode(&mut self) {
        let opcode: u8;

        opcode = self.read(self.pc);
        self.pc += 1;

        self.lookup_opcode(opcode);
        // Stores the address on the address bus
        self.read(self.pc);
        self.pc += 1;
    }

    pub fn read(&mut self, addr: u16) -> u8 {
        self.bus.control_bus = Cycle::Read;
        self.bus.addr_bus = addr;
        self.start_cycle();
        self.end_cycle();
        self.do_pipeline = true;
        self.bus.data_bus
    }

    pub fn write(&mut self, addr: u16, data: u8) {
        self.bus.control_bus = Cycle::Write;
        self.bus.addr_bus = addr;
        self.bus.data_bus = data;
        self.start_cycle();
        self.end_cycle();
        self.do_pipeline = false;
    }

    pub fn fetch_data(&mut self) -> u8 {
        match self.addr_mode_reg.as_ref().unwrap() {
            Accumulator => self.acc,
            Immediate => self.bus.data_bus,
            ZeroPage => self.read(self.bus.data_bus as u16),
            ZeroPageX => {
                self.read(self.bus.data_bus as u16);
                self.read((self.bus.addr_bus as u8).wrapping_add(self.x) as u16)
            }
            ZeroPageY => {
                self.read(self.bus.data_bus as u16);
                self.read((self.bus.addr_bus as u8).wrapping_add(self.y) as u16)
            }
            Absolute => {
                let addr_lsb = self.bus.data_bus;
                self.read(self.pc);
                self.pc += 1;
                self.read(u16::from_le_bytes([addr_lsb, self.bus.data_bus]))
            }
            AbsoluteX => {
                let (addr_lsb, carry) = self.bus.data_bus.overflowing_add(self.x);
                self.read(self.pc);
                self.pc += 1;
                let addr_msb = self.bus.data_bus;

                self.read(u16::from_le_bytes([addr_lsb, addr_msb]));
                if carry {
                    self.read(u16::from_le_bytes([addr_lsb, addr_msb.wrapping_add(1)]));
                }
                self.bus.data_bus
            }
            AbsoluteY => {
                let (addr_lsb, carry) = self.bus.data_bus.overflowing_add(self.y);
                self.read(self.pc);
                self.pc += 1;
                let addr_msb = self.bus.data_bus;

                self.read(u16::from_le_bytes([addr_lsb, addr_msb]));
                if carry {
                    self.read(u16::from_le_bytes([addr_lsb, addr_msb.wrapping_add(1)]));
                }
                self.bus.data_bus
            }
            IndirectX => {
                self.read(self.bus.data_bus as u16); // Cycle 3
                let addr_lsb = self.read((self.bus.addr_bus as u8).wrapping_add(self.x) as u16); // Cycle 4
                let addr_msb = self.read((self.bus.addr_bus as u8).wrapping_add(1) as u16); // Cycle 5
                self.read(u16::from_le_bytes([addr_lsb, addr_msb])) // Cycle 6
            }
            IndirectY => {
                let (addr_lsb, carry) = self.read(self.bus.data_bus as u16).overflowing_add(self.y); // Cycle 3
                let addr_msb = self.read((self.bus.addr_bus as u8).wrapping_add(1) as u16); // Cycle 4
                self.read(u16::from_le_bytes([addr_lsb, addr_msb])); // Cycle 5
                if carry {
                    self.read(u16::from_le_bytes([addr_lsb, addr_msb.wrapping_add(1)]));
                }
                self.bus.data_bus
            }
            _ => unimplemented!(),
        }
    }

    pub fn write_data(&mut self, data: u8) {
        match self.addr_mode_reg.as_ref().unwrap() {
            Accumulator => self.acc = data,
            ZeroPage => self.write(self.bus.data_bus as u16, data),
            ZeroPageX => {
                self.read(self.bus.data_bus as u16);
                self.write((self.bus.addr_bus as u8).wrapping_add(self.x) as u16, data);
            }
            ZeroPageY => {
                self.read(self.bus.data_bus as u16);
                self.write((self.bus.addr_bus as u8).wrapping_add(self.y) as u16, data);
            }
            Absolute => {
                let addr_lsb = self.bus.data_bus;
                self.read(self.pc);
                self.pc += 1;
                self.read(u16::from_le_bytes([addr_lsb, self.bus.data_bus]));
                self.write(self.bus.addr_bus, data);
            }
            AbsoluteX => {
                let (addr_lsb, carry) = self.bus.data_bus.overflowing_add(self.x);
                self.read(self.pc);
                self.pc += 1;
                self.read(u16::from_le_bytes([addr_lsb, self.bus.data_bus]));
                self.write(
                    u16::from_le_bytes([addr_lsb, self.bus.data_bus + carry as u8]),
                    data,
                );
            }
            AbsoluteY => {
                let (addr_lsb, carry) = self.bus.data_bus.overflowing_add(self.y);
                self.read(self.pc);
                self.pc += 1;
                self.read(u16::from_le_bytes([addr_lsb, self.bus.data_bus]));
                self.write(
                    u16::from_le_bytes([addr_lsb, self.bus.data_bus + carry as u8]),
                    data,
                );
            }
            IndirectX => {
                self.read(self.bus.data_bus as u16);
                let addr_lsb = self.read((self.bus.addr_bus as u8).wrapping_add(self.x) as u16); // Cycle 3
                let addr_msb = self.read((self.bus.addr_bus as u8).wrapping_add(1) as u16); // Cycle 4
                self.write(u16::from_le_bytes([addr_lsb, addr_msb]), data);
            }
            IndirectY => {
                let (addr_lsb, carry) = self.read(self.bus.data_bus as u16).overflowing_add(self.y);
                let addr_msb = self.read((self.bus.addr_bus as u8).wrapping_add(1) as u16);
                self.read(u16::from_le_bytes([addr_lsb, addr_msb]));
                self.write(
                    u16::from_le_bytes([addr_lsb, addr_msb.wrapping_add(carry as u8)]),
                    data,
                );
            }
            _ => unimplemented!(),
        }
    }

    pub fn execute_instruction(&mut self) {
        self.fetch_opcode();
        if let Some(instruction) = &self.instruction_reg {
            match instruction {
                NOP => {}
                LDA => self.lda(),
                LDX => self.ldx(),
                LDY => self.ldy(),
                _ => todo!(),
            }
            if self.do_pipeline {
                self.cycles -= 1;
            }
            self.handle_interrupt();
        };
    }

    /// Push a value to stack and decrement the stack pointer
    fn push_stack(&mut self, val: u8) {
        self.bus.addr_bus = self.sp as u16;
        self.bus.data_bus = val;
        self.bus.control_bus = Cycle::Write;
        self.sp = self.sp.wrapping_sub(1);
    }

    /// Increments the stack pointer and returns the value pulled out
    fn pull_stack(&mut self) -> u8 {
        self.sp = self.sp.wrapping_add(1);
        self.bus.addr_bus = (self.sp - 1) as u16;
        self.bus.control_bus = Cycle::Read;
        self.bus.data_bus
    }

    fn start_cycle(&mut self) {
        self.bus.request_raw();
    }

    fn poll_interrupt(&mut self) {
        match self.pending_interrupt {
            Some(Interrupt::Irq) => {
                if self.status.contains(Status::I) {
                    self.irq_detected = true;
                    self.pending_interrupt = None;
                }
            }
            Some(Interrupt::Nmi) => {
                if self.nmi_detected {
                    // An NMI interrupt shadows an IRQ interrupt
                    self.irq_detected = false;
                    self.nmi_detected = false;
                } else {
                    self.nmi_detected = true;
                }
            }
            None => {}
        }
        self.pending_interrupt = None;
    }

    /// Handles NMI and IRQ interrupts
    fn handle_interrupt(&mut self) {
        // TODO: Make this an actual instruction, not a function. Don't forget hijacking
        // And don't forget pipelining
    }

    /// Current behavior: checks for interupts, then increases internal total cycle count. \
    ///       `poll_interrupts` should be set for every instruction except for a [select few branching instructions.](https://www.nesdev.org/wiki/CPU_interrupts#Branch_instructions_and_interrupts) \
    fn end_cycle_raw(&mut self, poll_interrupts: bool) {
        if poll_interrupts {
            self.poll_interrupt();
        }

        // Todo: CPU clock logic
        self.cycles += 1
    }

    /// Shortcut to `end_cycle_raw(true)`
    fn end_cycle(&mut self) {
        self.end_cycle_raw(true);
    }

    // pub fn adc(&mut self, mode: AddressingMode) {
    //     config_modes! {
    //         mode, pc, self.cycles;
    //         Immediate(2),
    //         ZeroPage(3),
    //         ZeroPageX(4),
    //         Absolute(4),
    //         AbsoluteX(4, true),
    //         AbsoluteY(4, true),
    //         IndirectX(6),
    //         IndirectY(5, true),
    //     }

    //     let val = self.get_data(mode, pc);

    //     // TODO: Replace with carrying_add when it gets stabalized
    //     let (s1, c1) = self
    //         .acc
    //         .overflowing_add(self.status.contains(Status::C) as u8);
    //     let (s2, c2) = val.overflowing_add(s1);

    //     self.status.set(Status::C, c1 | c2);
    //     self.status.set(
    //         Status::V,
    //         // Checks if the signs changed if the sign of the operand and acc were the same
    //         ((s2 & 0x80) != (self.acc & 0x80)) && ((s2 & 0x80) != (val & 0x80)),
    //     );

    //     self.acc = s2;

    //     self.status.set(Status::Z, self.acc == 0);
    //     self.status.set(Status::N, self.acc & (1 << 7) != 0);
    // }
}
