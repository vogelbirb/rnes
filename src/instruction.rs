// use crate::Cpu;
// #[allow(unused_imports)]
// use AddressingMode::{
//     Absolute, AbsoluteX, AbsoluteY, Accumulator, Immediate, Implicit, IndirectX, IndirectY,
//     Relative, ZeroPage, ZeroPageX, ZeroPageY,
// };

/// Specifies several ways memory locations can be addressed by instructions.
#[derive(Debug)]
pub enum AddressingMode {
    /// Information to be manipulaed is implied by the instruction.
    Implicit,
    /// Operates directly on the accumulator.
    Accumulator,
    /// Operate directly on a constant supplied as an operand to the instruction.
    Immediate { val: u8 },
    /// Operates directly on the address supplied by the operand on zero page (0x00-0xFF).
    ZeroPage { addr: u8 },
    /// Same as [ZeroPage](AddressingMode::ZeroPage), but adds the value of the X register to the address supplied, wrapping if nesscessary.
    ZeroPageX { addr: u8 },
    /// Same as [ZeroPageX](AddressingMode::ZeroPageX), but operates on the Y register instead of X.
    ZeroPageY { addr: u8 },
    /// Operand is added to program counter if condition is true. Since the program counter is incremented by +2 regardless of the results, the target instruction must be from -126 to +129.
    Relative { addr: i8 },
    /// Operates on a full 16-bit address.
    Absolute { addr: u16 },
    /// Adds the contents of the X register to the address supplied.
    AbsoluteX { addr: u16 },
    /// Adds the contents of the Y register to the address supplied.
    AbsoluteY { addr: u16 },
    /// 16-bit address indentifies the address of the LSB of another address where the data can be found.
    Indirect { addr_lsb: u16 },
    /// Also known as pre-indexed, takes operand and adds it to the value of the X register (with zero page wraparound), to point to the the LSB of the target address.
    IndirectX { addr_lsb: u8 },
    /// Also known as post-indexed, same as [IndexedIndirect](AddressingMode::IndexedIndirect), but operates on the value of the Y register instead.
    IndirectY { addr_lsb: u8 },
}

#[allow(clippy::upper_case_acronyms)]
#[derive(Debug)]
pub enum Instruction {
    //===========================
    // Load/Store Operations
    //===========================
    /// Load Accumulator
    LDA(AddressingMode),
    /// Load X Register
    LDX(AddressingMode),
    /// Load Y Register
    LDY(AddressingMode),
    /// Store Accumulator
    STA(AddressingMode),
    /// Store X Register
    STX(AddressingMode),
    /// Store Y Register
    STY(AddressingMode),

    //===========================
    // Register Transfers
    //===========================
    /// Transfer accumulator to X
    TAX(AddressingMode),
    /// Transfer accumulator to Y
    TAY(AddressingMode),
    /// Transfer X to accumulator
    TXA(AddressingMode),
    /// Transfer Y to accumulator
    TYA(AddressingMode),

    //===========================
    // Stack Operations
    //===========================
    /// Transfer stack pointer to X
    TSX(AddressingMode),
    /// Transfer X to stack pointer
    TXS(AddressingMode),
    /// Push accumulator on stack
    PHA(AddressingMode),
    /// Push processor status on stack
    PHP(AddressingMode),
    /// Pull accumulator from stack
    PLA(AddressingMode),
    /// Pull processor status from stack
    PLP(AddressingMode),

    //===========================
    // Logical
    //===========================
    /// Logical AND
    AND(AddressingMode),
    /// Exclusive OR
    EOR(AddressingMode),
    /// Logical Inclusive OR
    ORA(AddressingMode),
    /// Bit Test
    BIT(AddressingMode),

    //===========================
    // Arithmetic
    //===========================
    /// Add with Carry
    ADC(AddressingMode),
    /// Subtract with Carry
    SBC(AddressingMode),
    /// Compare accumulator
    CMP(AddressingMode),
    /// Compare X register
    CPX(AddressingMode),
    /// Compare Y register
    CPY(AddressingMode),

    //===========================
    // Increments and Decrements
    //===========================
    /// Increment a memory location
    INC(AddressingMode),
    /// Increment the X register
    INX(AddressingMode),
    /// Increment the Y register
    INY(AddressingMode),
    /// Decrement a memory location
    DEC(AddressingMode),
    /// Decrement the X register
    DEX(AddressingMode),
    /// Decrement the Y register
    DEY(AddressingMode),

    //===========================
    // Shifts
    //===========================
    /// Arithmetic Shift Left
    ASL(AddressingMode),
    /// Logical Shift Right
    LSR(AddressingMode),
    /// Rotate Left
    ROL(AddressingMode),
    /// Rotate Right
    ROR(AddressingMode),

    //===========================
    // Jumps and Calls
    //===========================
    /// Jump to another location
    JMP(AddressingMode),
    /// Jump to a subroutine
    JSR(AddressingMode),
    /// Return from subroutine
    RTS(AddressingMode),

    //===========================
    // Branches
    //===========================
    /// Branch if carry flag clear
    BCC(AddressingMode),
    /// Branch if carry flag set
    BCS(AddressingMode),
    /// Branch if zero flag set
    BEQ(AddressingMode),
    /// Branch if negative flag set
    BMI(AddressingMode),
    /// Branch if zero flag clear
    BNE(AddressingMode),
    /// Branch negative flag clear
    BPL(AddressingMode),
    /// Branch if overflow flag clear
    BVC(AddressingMode),
    /// Branch if overflow flag set
    BVS(AddressingMode),

    //===========================
    // Status Flag Changes
    //===========================
    /// Clear carry flag
    CLC(AddressingMode),
    /// Clear decimal mode flag
    CLD(AddressingMode),
    /// Clear interrupt disable flag
    CLI(AddressingMode),
    /// Clear overflow flag
    CLV(AddressingMode),
    /// Set carry flag
    SEC(AddressingMode),
    /// Set decimal mode flag
    SED(AddressingMode),
    /// Set interrupt disable flag
    SEI(AddressingMode),

    //===========================
    // System Function
    //===========================
    /// Force an interrupt
    BRK(AddressingMode),
    /// No Operation
    NOP(AddressingMode),
    /// Return from Interrupt
    RTI(AddressingMode),
}

// TODO: Get rid of the useless assignment in here
#[macro_export]
macro_rules! gen_pattern {
    (Implicit($field_name:ident)) => {
        AddressingMode::Implicit
    };
    (Accumulator($field_name:ident)) => {
        AddressingMode::Accumulator
    };
    (Immediate($field_name:ident)) => {
        AddressingMode::Immediate { val: $field_name }
    };
    (ZeroPage($field_name:ident)) => {
        AddressingMode::ZeroPage { addr: $field_name }
    };
    (ZeroPageX($field_name:ident)) => {
        AddressingMode::ZeroPageX { addr: $field_name }
    };
    (ZeroPageY($field_name:ident)) => {
        AddressingMode::ZeroPageY { addr: $field_name }
    };
    (Relative($field_name:ident)) => {
        AddressingMode::Relative { addr: $field_name }
    };
    (Absolute($field_name:ident)) => {
        AddressingMode::Absolute { addr: $field_name }
    };
    (AbsoluteX($field_name:ident)) => {
        AddressingMode::AbsoluteX { addr: $field_name }
    };
    (AbsoluteY($field_name:ident)) => {
        AddressingMode::AbsoluteY { addr: $field_name }
    };
    (Indirect($field_name:ident)) => {
        AddressingMode::Indirect {
            addr_lsb: $field_name,
        }
    };
    (IndirectX($field_name:ident)) => {
        AddressingMode::IndirectX {
            addr_lsb: $field_name,
        }
    };
    (IndirectY($field_name:ident)) => {
        AddressingMode::IndirectY {
            addr_lsb: $field_name,
        }
    };
}

#[macro_export]
macro_rules! gen_expr {
    (AbsoluteX($page_crossing_var:ident, $cycles_ref:expr, $cycles:expr $(, $page_crossing:expr)?)) => {
        $cycles_ref += $cycles;
        $($page_crossing_var = $page_crossing)?
    };
    (AbsoluteY($page_crossing_var:ident, $cycles_ref:expr, $cycles:expr $(, $page_crossing:expr)?)) => {
        $cycles_ref += $cycles;
        $($page_crossing_var = $page_crossing)?
    };
    (IndirectX($page_crossing_var:ident, $cycles_ref:expr, $cycles:expr $(, $page_crossing:expr)?)) => {
        $cycles_ref += $cycles;
        $($page_crossing_var = $page_crossing)?
    };
    (IndirectY($page_crossing_var:ident, $cycles_ref:expr, $cycles:expr $(, $page_crossing:expr)?)) => {
        $cycles_ref += $cycles;
        $($page_crossing_var = $page_crossing)?
    };
    ($other:ident($page_crossing_var:ident, $cycles_ref:expr, $cycles:expr $(, $page_crossing:expr)? )) => {
        $cycles_ref += $cycles;
    };
}

#[macro_export]
macro_rules! config_modes {
    ($select_mode:expr, $page_crossing_var:ident, $cycles_ref:expr; $($mode:ident($cycles:expr $(, $page_crossing:expr)?)),* $(,)?) => {
        use crate::{gen_pattern, gen_expr};
        #[allow(unused_mut)]
        let mut $page_crossing_var = false;
        match $select_mode {
            $(
                gen_pattern!($mode(_field)) => { gen_expr!($mode($page_crossing_var, $cycles_ref, $cycles $(, $page_crossing)?)); },
            )*
            _ => panic!("Attempted to execute instruction with invalid addressing mode"),
        }
    };
}

impl Instruction {
    // pub fn run(self, cpu: &mut Cpu) {
    //     match self {
    //         Instruction::LDA(mode) => cpu.lda(mode),
    //         Instruction::LDX(mode) => cpu.ldx(mode),
    //         Instruction::LDY(mode) => cpu.ldy(mode),
    //         Instruction::STA(mode) => cpu.sta(mode),
    //         Instruction::STX(mode) => cpu.stx(mode),
    //         _ => unimplemented!(),
    //     }
    // }
}

type Mem<'a> = &'a [u8; 0x10000];

pub fn indirect(mem: Mem, addr: usize, _nope: u8) -> usize {
    let addr = u16::from_le_bytes(mem[addr..addr + 1].try_into().unwrap());

    addr as usize
}

pub fn indirect_xy(mem: Mem, addr: usize, reg_val: u8, cycles: Option<&mut usize>) -> usize {
    let lsb = addr + reg_val as usize;
    let result = u16::from_le_bytes(mem[lsb..lsb + 1].try_into().unwrap()) as usize;

    if result & 0xF0 == addr & 0xF0 && cycles.is_some() {
        *cycles.unwrap() += 1;
    }

    addr as usize
}

pub fn absolute_xy(addr: usize, reg_val: u8, cycles: Option<&mut usize>) -> usize {
    let result = addr + reg_val as usize;
    if result & 0xF0 == addr & 0xF0 && cycles.is_some() {
        *cycles.unwrap() += 1;
    }

    result
}

// pub fn match_mode(mode: AddressingMode, cpu: &mut Cpu, config: &str) -> usize {
//     let config: Vec<HashMap<String, Option<&str>>> = config.split(',').map(|val| {
//         let mut map = HashMap::new();
//         let attributes = val.trim().split(':').collect::<Vec<&str>>();
//         map.insert(String::from("AddressingMode"), attributes.get(0).copied());
//         map.insert(String::from("Cycles"), attributes.get(1).copied());
//         map.insert(String::from("PageCrossing"), attributes.get(2).copied());
//         map
//     }).collect::<Vec<HashMap<String, Option<&str>>>>();

//     match mode {
//         AddressingMode::Implicit => { },
//         AddressingMode::Accumulator => {},
//         AddressingMode::Immediate { val } => { val },
//         AddressingMode::ZeroPage { addr } => {  },
//         AddressingMode::ZeroPageX { addr } => {},
//         AddressingMode::ZeroPageY { addr } => {},
//         AddressingMode::Relative { addr } => {},
//         AddressingMode::Absolute { addr } => {},
//         AddressingMode::AbsoluteX { addr } => {},
//         AddressingMode::AbsoluteY { addr } => {},
//         AddressingMode::Indirect { addr_lsb } => {},
//         AddressingMode::IndirectX { addr_lsb } => {},
//         AddressingMode::IndirectY { addr_lsb } => {},
//     };
//     0
// }
