#![allow(dead_code)]

mod cpu;
mod instruction;

use std::time::Instant;

pub use cpu::Cpu;

use crate::cpu::Status;

fn main() {
    env_logger::init();
    let mut cpu = Cpu::startup();

    // Tests for the ADC instruction so I can understand it
    cpu.adc(instruction::AddressingMode::Immediate { val: 255 });

    println!("cpu.acc = {}", cpu.acc);
    println!("carry = {}", cpu.status.contains(Status::C));
    println!("overflow = {}", cpu.status.contains(Status::V));

    cpu.adc(instruction::AddressingMode::Immediate { val: 125 });

    println!("cpu.acc = {}", cpu.acc);
    println!("carry = {}", cpu.status.contains(Status::C));
    println!("overflow = {}", cpu.status.contains(Status::V));

    println!("The result is {:X}{:X}", cpu.status.contains(Status::C) as u8, cpu.acc);
}
