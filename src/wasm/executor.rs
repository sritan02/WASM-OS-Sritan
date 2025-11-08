use crate::wasm::types::*;
use crate::wasm::memory::LinearMemory;
use crate::sandbox::Sandbox;
use anyhow::{Result, bail};
use std::collections::HashMap;

pub struct WasmExecutor {
    module: WasmModule,
    memory: Option<LinearMemory>,
    stack: Vec<Value>,
    locals: Vec<Value>,
    call_stack: Vec<CallFrame>,
    sandbox: Sandbox,
    metrics: ExecutionMetrics,
}

#[derive(Debug)]
struct CallFrame {
    func_idx: u32,
    locals_start: usize,
    return_arity: usize,
}

#[derive(Debug, Default)]
pub struct ExecutionMetrics {
    pub instructions_executed: u64,
    pub memory_usage: usize,
    pub syscall_count: u64,
    pub execution_time_ms: u64,
}

impl WasmExecutor {
    pub fn new(module: WasmModule, sandbox: Sandbox) -> Result<Self> {
        let memory = if let Some(mem_type) = &module.memory {
            Some(LinearMemory::new(mem_type.min, mem_type.max))
        } else {
            None
        };

        Ok(Self {
            module,
            memory,
            stack: Vec::new(),
            locals: Vec::new(),
            call_stack: Vec::new(),
            sandbox,
            metrics: ExecutionMetrics::default(),
        })
    }

    pub fn call_function(&mut self, name: &str, args: Vec<Value>) -> Result<Vec<Value>> {
        let func_idx = match self.module.exports.get(name) {
            Some(Export::Function(idx)) => *idx,
            Some(_) => bail!("Export is not a function"),
            None => bail!("Function not found: {}", name),
        };

        self.stack.extend(args);
        
        // Check if it's an import (syscall) or local function
        if (func_idx as usize) < self.module.imports.len() {
            self.handle_syscall(func_idx)?;
        } else {
            let local_func_idx = func_idx - self.module.imports.len() as u32;
            self.execute_function(local_func_idx)?;
        }
        
        // Get function type for result handling
        let func_type = if (func_idx as usize) < self.module.imports.len() {
            // For imports, we need to look up the type differently
            // For now, assume no return values for syscalls
            return Ok(Vec::new());
        } else {
            let local_func_idx = func_idx - self.module.imports.len() as u32;
            &self.module.types[self.module.functions[local_func_idx as usize].type_idx as usize]
        };
        
        let mut results = Vec::new();
        for _ in 0..func_type.results.len() {
            results.push(self.stack.pop().unwrap_or(Value::I32(0)));
        }
        results.reverse();
        Ok(results)
    }

    fn execute_function(&mut self, func_idx: u32) -> Result<()> {
        let function = &self.module.functions[func_idx as usize].clone();
        let func_type = &self.module.types[function.type_idx as usize];
        
        // Set up locals
        let locals_start = self.locals.len();
        
        // Parameters
        for _ in 0..func_type.params.len() {
            if let Some(val) = self.stack.pop() {
                self.locals.push(val);
            } else {
                bail!("Not enough arguments on stack");
            }
        }
        
        // Local variables
        for val_type in &function.locals {
            self.locals.push(match val_type {
                ValType::I32 => Value::I32(0),
                ValType::I64 => Value::I64(0),
                ValType::F32 => Value::F32(0.0),
                ValType::F64 => Value::F64(0.0),
            });
        }

        self.call_stack.push(CallFrame {
            func_idx,
            locals_start,
            return_arity: func_type.results.len(),
        });

        self.execute_instructions(&function.body)?;

        // Clean up
        self.call_stack.pop();
        self.locals.truncate(locals_start);
        
        Ok(())
    }

    fn execute_instructions(&mut self, bytecode: &[u8]) -> Result<()> {
        let mut pc = 0;
        
        while pc < bytecode.len() {
            self.metrics.instructions_executed += 1;
            
            // Check execution limits
            self.sandbox.check_limits(&self.metrics)?;
            
            let opcode = bytecode[pc];
            pc += 1;

            match opcode {
                // Constants
                0x41 => { // i32.const
                    let (value, consumed) = self.read_leb128_i32(&bytecode[pc..])?;
                    pc += consumed;
                    self.stack.push(Value::I32(value));
                }
                0x42 => { // i64.const
                    let (value, consumed) = self.read_leb128_i64(&bytecode[pc..])?;
                    pc += consumed;
                    self.stack.push(Value::I64(value));
                }
                
                // Arithmetic
                0x6A => { // i32.add
                    let b = self.pop_i32()?;
                    let a = self.pop_i32()?;
                    self.stack.push(Value::I32(a.wrapping_add(b)));
                }
                0x6B => { // i32.sub
                    let b = self.pop_i32()?;
                    let a = self.pop_i32()?;
                    self.stack.push(Value::I32(a.wrapping_sub(b)));
                }
                0x6C => { // i32.mul
                    let b = self.pop_i32()?;
                    let a = self.pop_i32()?;
                    self.stack.push(Value::I32(a.wrapping_mul(b)));
                }
                
                // Local variables
                0x20 => { // local.get
                    let (idx, consumed) = self.read_leb128_u32(&bytecode[pc..])?;
                    pc += consumed;
                    let value = self.locals[idx as usize].clone();
                    self.stack.push(value);
                }
                0x21 => { // local.set
                    let (idx, consumed) = self.read_leb128_u32(&bytecode[pc..])?;
                    pc += consumed;
                    let value = self.stack.pop().ok_or_else(|| anyhow::anyhow!("Stack underflow"))?;
                    self.locals[idx as usize] = value;
                }
                
                // Memory operations
                0x28 => { // i32.load
                    let (_align, consumed1) = self.read_leb128_u32(&bytecode[pc..])?;
                    pc += consumed1;
                    let (offset, consumed2) = self.read_leb128_u32(&bytecode[pc..])?;
                    pc += consumed2;
                    
                    let addr = self.pop_i32()? as u32 + offset;
                    if let Some(memory) = &self.memory {
                        let value = memory.load_i32(addr)?;
                        self.stack.push(Value::I32(value));
                    } else {
                        bail!("No memory defined");
                    }
                }
                0x36 => { // i32.store
                    let (_align, consumed1) = self.read_leb128_u32(&bytecode[pc..])?;
                    pc += consumed1;
                    let (offset, consumed2) = self.read_leb128_u32(&bytecode[pc..])?;
                    pc += consumed2;
                    
                    let value = self.pop_i32()?;
                    let addr = self.pop_i32()? as u32 + offset;
                    if let Some(memory) = &mut self.memory {
                        memory.store_i32(addr, value)?;
                    } else {
                        bail!("No memory defined");
                    }
                }
                
                // Control flow
                0x0F => break, // return
                0x00 => {}, // unreachable
                0x01 => {}, // nop
                0x1A => { // drop
                    self.stack.pop().ok_or_else(|| anyhow::anyhow!("Stack underflow"))?;
                }
                
                // Function calls
                0x10 => { // call
                    let (func_idx, consumed) = self.read_leb128_u32(&bytecode[pc..])?;
                    pc += consumed;
                    
                    // Check if it's an import (syscall)
                    if (func_idx as usize) < self.module.imports.len() {
                        self.handle_syscall(func_idx)?;
                    } else {
                        let adjusted_idx = func_idx - self.module.imports.len() as u32;
                        self.execute_function(adjusted_idx)?;
                    }
                }
                
                _ => bail!("Unsupported opcode: 0x{:02x}", opcode),
            }
        }
        
        Ok(())
    }

    fn handle_syscall(&mut self, func_idx: u32) -> Result<()> {
        self.metrics.syscall_count += 1;
        
        // Find the import name
        let import_name = self.module.imports.keys().nth(func_idx as usize)
            .ok_or_else(|| anyhow::anyhow!("Invalid import index"))?;
        
        self.sandbox.handle_syscall(import_name, &mut self.stack)?;
        Ok(())
    }

    fn pop_i32(&mut self) -> Result<i32> {
        match self.stack.pop() {
            Some(Value::I32(val)) => Ok(val),
            _ => bail!("Expected i32 on stack"),
        }
    }

    fn read_leb128_u32(&self, data: &[u8]) -> Result<(u32, usize)> {
        let mut result = 0u32;
        let mut shift = 0;
        let mut pos = 0;
        
        loop {
            if pos >= data.len() {
                bail!("Unexpected end of LEB128");
            }
            let byte = data[pos];
            pos += 1;
            
            result |= ((byte & 0x7F) as u32) << shift;
            if byte & 0x80 == 0 {
                break;
            }
            shift += 7;
            if shift >= 32 {
                bail!("LEB128 overflow");
            }
        }
        
        Ok((result, pos))
    }

    fn read_leb128_i32(&self, data: &[u8]) -> Result<(i32, usize)> {
        let (unsigned, consumed) = self.read_leb128_u32(data)?;
        Ok((unsigned as i32, consumed))
    }

    fn read_leb128_i64(&self, data: &[u8]) -> Result<(i64, usize)> {
        let mut result = 0i64;
        let mut shift = 0;
        let mut pos = 0;
        
        loop {
            if pos >= data.len() {
                bail!("Unexpected end of LEB128");
            }
            let byte = data[pos];
            pos += 1;
            
            result |= ((byte & 0x7F) as i64) << shift;
            if byte & 0x80 == 0 {
                if shift < 64 && (byte & 0x40) != 0 {
                    result |= !0 << (shift + 7);
                }
                break;
            }
            shift += 7;
            if shift >= 64 {
                bail!("LEB128 overflow");
            }
        }
        
        Ok((result, pos))
    }

    pub fn get_metrics(&self) -> &ExecutionMetrics {
        &self.metrics
    }
}