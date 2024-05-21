#![allow(dead_code)]

mod bus;
mod cpu;
mod mapper;

pub use cpu::Cpu;

use crate::mapper::Mapper;

fn main() {
    env_logger::init();

    let mut cpu = Cpu::new();
    let mut bank1 = [0xEA; 0x4000];
    bank1[0] = 0xA9;
    bank1[1] = 0xFF;

    bank1[0x3FFC] = 0;
    bank1[0x3FFD] = 0x80;
    match cpu.bus.mapper {
        Mapper::Nrom(ref mut nrom) => nrom.load_rom(bank1, None),
    }

    cpu.reset();

    cpu.execute_instruction();

    println!("PC: ${:X}", cpu.pc);
    println!("SP: ${:X}", cpu.sp);
    println!("Acc: ${:X}", cpu.acc);
    println!("Cycles: {}", cpu.cycles);
    println!("Status: {:?}", cpu.status);
    println!();
    println!("Address Bus: ${:X}", cpu.bus.addr_bus);
    println!("Data Bus: ${:X}", cpu.bus.data_bus);
    println!("Control Bus: {:?}", cpu.bus.control_bus);
}
