#![allow(dead_code)]

mod cpu;
mod instruction;

use std::time::Instant;

pub use cpu::Cpu;

fn main() {
    env_logger::init();
    let mut cpu = Cpu::startup();

    let mut results: Vec<u128> = Vec::new();

    let start = Instant::now();
    while cpu.cycles < 1_790_000 {
        let instant = Instant::now();
        cpu.lda(instruction::AddressingMode::Immediate { val: -69_i8 as u8 });
        results.push(instant.elapsed().as_nanos());
    }

    let end = start.elapsed().as_secs_f64();
    println!("Tooks {} seconds", end);
    println!(
        "Avg time (ns): {}",
        results.iter().copied().reduce(|acc, e| acc + e).unwrap() / results.len() as u128
    );
    println!(
        "Took {} ns.",
        results.iter().copied().reduce(|acc, e| acc + e).unwrap()
    );
    println!("Ran {} times", results.len());

    println!("Acc: {}", cpu.acc as i8);
    println!("Cycles: {}", cpu.cycles);
    println!("Zero: {}", cpu.status.bits() & 0b00000010 != 0);
    println!("Negative: {}", cpu.status.bits() & 0b10000000 != 0);
}
