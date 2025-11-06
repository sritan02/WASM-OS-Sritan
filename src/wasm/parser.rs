use crate::wasm::types::*;
use std::collections::HashMap;
use anyhow::{Result, bail};

pub struct WasmParser<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> WasmParser<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }

    pub fn parse(&mut self) -> Result<WasmModule> {
        // Check magic number
        if self.read_u32()? != 0x6d736100 {
            bail!("Invalid WASM magic number");
        }
        
        // Check version
        if self.read_u32()? != 0x01 {
            bail!("Unsupported WASM version");
        }

        let mut module = WasmModule {
            types: Vec::new(),
            functions: Vec::new(),
            memory: None,
            exports: HashMap::new(),
            imports: HashMap::new(),
            start: None,
            code: Vec::new(),
        };

        while self.pos < self.data.len() {
            let section_id = self.read_u8()?;
            let section_size = self.read_leb128_u32()? as usize;
            let section_start = self.pos;

            match section_id {
                1 => self.parse_type_section(&mut module)?,
                2 => self.parse_import_section(&mut module)?,
                3 => self.parse_function_section(&mut module)?,
                5 => self.parse_memory_section(&mut module)?,
                7 => self.parse_export_section(&mut module)?,
                8 => self.parse_start_section(&mut module)?,
                10 => self.parse_code_section(&mut module)?,
                _ => {
                    // Skip unknown sections
                    self.pos = section_start + section_size;
                }
            }
        }

        Ok(module)
    }

    fn parse_type_section(&mut self, module: &mut WasmModule) -> Result<()> {
        let count = self.read_leb128_u32()?;
        for _ in 0..count {
            let form = self.read_u8()?;
            if form != 0x60 {
                bail!("Invalid function type form");
            }
            
            let param_count = self.read_leb128_u32()?;
            let mut params = Vec::new();
            for _ in 0..param_count {
                params.push(self.read_val_type()?);
            }
            
            let result_count = self.read_leb128_u32()?;
            let mut results = Vec::new();
            for _ in 0..result_count {
                results.push(self.read_val_type()?);
            }
            
            module.types.push(FuncType { params, results });
        }
        Ok(())
    }

    fn parse_import_section(&mut self, module: &mut WasmModule) -> Result<()> {
        let count = self.read_leb128_u32()?;
        for _ in 0..count {
            let module_name = self.read_string()?;
            let name = self.read_string()?;
            let kind = self.read_u8()?;
            
            match kind {
                0 => {
                    let type_idx = self.read_leb128_u32()?;
                    module.imports.insert(format!("{}::{}", module_name, name), Import::Function(type_idx));
                }
                _ => bail!("Unsupported import kind"),
            }
        }
        Ok(())
    }

    fn parse_function_section(&mut self, module: &mut WasmModule) -> Result<()> {
        let count = self.read_leb128_u32()?;
        for _ in 0..count {
            let type_idx = self.read_leb128_u32()?;
            module.functions.push(Function {
                type_idx,
                locals: Vec::new(),
                body: Vec::new(),
            });
        }
        Ok(())
    }

    fn parse_memory_section(&mut self, module: &mut WasmModule) -> Result<()> {
        let count = self.read_leb128_u32()?;
        if count > 1 {
            bail!("Multiple memories not supported");
        }
        if count == 1 {
            let flags = self.read_u8()?;
            let min = self.read_leb128_u32()?;
            let max = if flags & 0x01 != 0 {
                Some(self.read_leb128_u32()?)
            } else {
                None
            };
            module.memory = Some(MemoryType { min, max });
        }
        Ok(())
    }

    fn parse_export_section(&mut self, module: &mut WasmModule) -> Result<()> {
        let count = self.read_leb128_u32()?;
        for _ in 0..count {
            let name = self.read_string()?;
            let kind = self.read_u8()?;
            let index = self.read_leb128_u32()?;
            
            let export = match kind {
                0 => Export::Function(index),
                2 => Export::Memory(index),
                _ => bail!("Unsupported export kind"),
            };
            
            module.exports.insert(name, export);
        }
        Ok(())
    }

    fn parse_start_section(&mut self, module: &mut WasmModule) -> Result<()> {
        module.start = Some(self.read_leb128_u32()?);
        Ok(())
    }

    fn parse_code_section(&mut self, module: &mut WasmModule) -> Result<()> {
        let count = self.read_leb128_u32()?;
        for i in 0..count {
            let body_size = self.read_leb128_u32()? as usize;
            let body_start = self.pos;
            
            let local_count = self.read_leb128_u32()?;
            let mut locals = Vec::new();
            for _ in 0..local_count {
                let count = self.read_leb128_u32()?;
                let val_type = self.read_val_type()?;
                for _ in 0..count {
                    locals.push(val_type);
                }
            }
            
            let body_end = body_start + body_size;
            let body = self.data[self.pos..body_end - 1].to_vec(); // -1 for end marker
            self.pos = body_end;
            
            if (i as usize) < module.functions.len() {
                module.functions[i as usize].locals = locals;
                module.functions[i as usize].body = body;
            }
        }
        Ok(())
    }

    fn read_u8(&mut self) -> Result<u8> {
        if self.pos >= self.data.len() {
            bail!("Unexpected end of data");
        }
        let val = self.data[self.pos];
        self.pos += 1;
        Ok(val)
    }

    fn read_u32(&mut self) -> Result<u32> {
        if self.pos + 4 > self.data.len() {
            bail!("Unexpected end of data");
        }
        let val = u32::from_le_bytes([
            self.data[self.pos],
            self.data[self.pos + 1],
            self.data[self.pos + 2],
            self.data[self.pos + 3],
        ]);
        self.pos += 4;
        Ok(val)
    }

    fn read_leb128_u32(&mut self) -> Result<u32> {
        let mut result = 0u32;
        let mut shift = 0;
        loop {
            let byte = self.read_u8()?;
            result |= ((byte & 0x7F) as u32) << shift;
            if byte & 0x80 == 0 {
                break;
            }
            shift += 7;
            if shift >= 32 {
                bail!("LEB128 overflow");
            }
        }
        Ok(result)
    }

    fn read_string(&mut self) -> Result<String> {
        let len = self.read_leb128_u32()? as usize;
        if self.pos + len > self.data.len() {
            bail!("String length exceeds data");
        }
        let bytes = &self.data[self.pos..self.pos + len];
        self.pos += len;
        Ok(String::from_utf8_lossy(bytes).to_string())
    }

    fn read_val_type(&mut self) -> Result<ValType> {
        match self.read_u8()? {
            0x7F => Ok(ValType::I32),
            0x7E => Ok(ValType::I64),
            0x7D => Ok(ValType::F32),
            0x7C => Ok(ValType::F64),
            _ => bail!("Invalid value type"),
        }
    }
}