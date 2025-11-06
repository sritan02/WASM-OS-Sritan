use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct WasmModule {
    pub types: Vec<FuncType>,
    pub functions: Vec<Function>,
    pub memory: Option<MemoryType>,
    pub exports: HashMap<String, Export>,
    pub imports: HashMap<String, Import>,
    pub start: Option<u32>,
    pub code: Vec<u8>,
}

#[derive(Debug, Clone)]
pub struct FuncType {
    pub params: Vec<ValType>,
    pub results: Vec<ValType>,
}

#[derive(Debug, Clone)]
pub struct Function {
    pub type_idx: u32,
    pub locals: Vec<ValType>,
    pub body: Vec<u8>,
}

#[derive(Debug, Clone)]
pub struct MemoryType {
    pub min: u32,
    pub max: Option<u32>,
}

#[derive(Debug, Clone)]
pub enum Export {
    Function(u32),
    Memory(u32),
}

#[derive(Debug, Clone)]
pub enum Import {
    Function(u32),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ValType {
    I32,
    I64,
    F32,
    F64,
}

#[derive(Debug, Clone)]
pub enum Value {
    I32(i32),
    I64(i64),
    F32(f32),
    F64(f64),
}

#[derive(Debug, Clone)]
pub enum Instruction {
    // Control
    Unreachable,
    Nop,
    Block(Vec<Instruction>),
    Loop(Vec<Instruction>),
    If(Vec<Instruction>, Vec<Instruction>),
    Br(u32),
    BrIf(u32),
    Return,
    Call(u32),
    CallIndirect(u32),
    
    // Parametric
    Drop,
    Select,
    
    // Variable
    LocalGet(u32),
    LocalSet(u32),
    LocalTee(u32),
    GlobalGet(u32),
    GlobalSet(u32),
    
    // Memory
    I32Load(u32, u32),
    I64Load(u32, u32),
    F32Load(u32, u32),
    F64Load(u32, u32),
    I32Store(u32, u32),
    I64Store(u32, u32),
    F32Store(u32, u32),
    F64Store(u32, u32),
    MemorySize,
    MemoryGrow,
    
    // Numeric
    I32Const(i32),
    I64Const(i64),
    F32Const(f32),
    F64Const(f64),
    
    I32Add,
    I32Sub,
    I32Mul,
    I32DivS,
    I32DivU,
    I32RemS,
    I32RemU,
    I32And,
    I32Or,
    I32Xor,
    I32Shl,
    I32ShrS,
    I32ShrU,
    I32Rotl,
    I32Rotr,
    
    I32Eqz,
    I32Eq,
    I32Ne,
    I32LtS,
    I32LtU,
    I32GtS,
    I32GtU,
    I32LeS,
    I32LeU,
    I32GeS,
    I32GeU,
}