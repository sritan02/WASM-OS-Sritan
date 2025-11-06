use anyhow::{Result, bail};

pub struct LinearMemory {
    data: Vec<u8>,
    min_pages: u32,
    max_pages: Option<u32>,
}

impl LinearMemory {
    pub fn new(min_pages: u32, max_pages: Option<u32>) -> Self {
        let initial_size = (min_pages as usize) * 65536; // 64KB pages
        Self {
            data: vec![0; initial_size],
            min_pages,
            max_pages,
        }
    }

    pub fn size(&self) -> u32 {
        (self.data.len() / 65536) as u32
    }

    pub fn grow(&mut self, pages: u32) -> Result<u32> {
        let current_pages = self.size();
        let new_pages = current_pages + pages;
        
        if let Some(max) = self.max_pages {
            if new_pages > max {
                bail!("Memory growth exceeds maximum");
            }
        }
        
        let new_size = (new_pages as usize) * 65536;
        self.data.resize(new_size, 0);
        Ok(current_pages)
    }

    pub fn load_i32(&self, addr: u32) -> Result<i32> {
        self.check_bounds(addr, 4)?;
        let bytes = &self.data[addr as usize..addr as usize + 4];
        Ok(i32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    }

    pub fn load_i64(&self, addr: u32) -> Result<i64> {
        self.check_bounds(addr, 8)?;
        let bytes = &self.data[addr as usize..addr as usize + 8];
        Ok(i64::from_le_bytes([
            bytes[0], bytes[1], bytes[2], bytes[3],
            bytes[4], bytes[5], bytes[6], bytes[7],
        ]))
    }

    pub fn load_f32(&self, addr: u32) -> Result<f32> {
        self.check_bounds(addr, 4)?;
        let bytes = &self.data[addr as usize..addr as usize + 4];
        Ok(f32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    }

    pub fn load_f64(&self, addr: u32) -> Result<f64> {
        self.check_bounds(addr, 8)?;
        let bytes = &self.data[addr as usize..addr as usize + 8];
        Ok(f64::from_le_bytes([
            bytes[0], bytes[1], bytes[2], bytes[3],
            bytes[4], bytes[5], bytes[6], bytes[7],
        ]))
    }

    pub fn store_i32(&mut self, addr: u32, value: i32) -> Result<()> {
        self.check_bounds(addr, 4)?;
        let bytes = value.to_le_bytes();
        self.data[addr as usize..addr as usize + 4].copy_from_slice(&bytes);
        Ok(())
    }

    pub fn store_i64(&mut self, addr: u32, value: i64) -> Result<()> {
        self.check_bounds(addr, 8)?;
        let bytes = value.to_le_bytes();
        self.data[addr as usize..addr as usize + 8].copy_from_slice(&bytes);
        Ok(())
    }

    pub fn store_f32(&mut self, addr: u32, value: f32) -> Result<()> {
        self.check_bounds(addr, 4)?;
        let bytes = value.to_le_bytes();
        self.data[addr as usize..addr as usize + 4].copy_from_slice(&bytes);
        Ok(())
    }

    pub fn store_f64(&mut self, addr: u32, value: f64) -> Result<()> {
        self.check_bounds(addr, 8)?;
        let bytes = value.to_le_bytes();
        self.data[addr as usize..addr as usize + 8].copy_from_slice(&bytes);
        Ok(())
    }

    fn check_bounds(&self, addr: u32, size: u32) -> Result<()> {
        if addr as usize + size as usize > self.data.len() {
            bail!("Memory access out of bounds");
        }
        Ok(())
    }
}