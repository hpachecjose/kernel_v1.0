//! DMA Buffer Allocation for Zero-Copy Multimodal Data (F-002)

use super::physical::{allocate_page, free_page, PhysAddr};
use spin::Mutex;

pub type BufferHandle = usize;

#[derive(Debug, Clone, Copy)]
pub struct BufferMetadata {
    pub format: BufferFormat,
    pub timestamp: u64,
    pub source_id: u32,
    pub size: usize,
}

#[derive(Debug, Clone, Copy)]
pub enum BufferFormat {
    Text,
    Audio,
    Image,
    Video,
    Sensor,
}

struct DmaBuffer {
    phys_addr: PhysAddr,
    size: usize,
    metadata: BufferMetadata,
    in_use: bool,
}

const MAX_DMA_BUFFERS: usize = 64;

static DMA_BUFFERS: Mutex<[Option<DmaBuffer>; MAX_DMA_BUFFERS]> = 
    Mutex::new([None; MAX_DMA_BUFFERS]);

pub fn init() {
    // Pre-allocate DMA buffer pool
}

/// Allocate a DMA-capable buffer with metadata (F-002)
/// Target: <50µs for buffer allocation
pub fn allocate_dma_buffer(size: usize, metadata: BufferMetadata) -> Result<BufferHandle, &'static str> {
    let mut buffers = DMA_BUFFERS.lock();
    
    // Find free slot
    for (i, slot) in buffers.iter_mut().enumerate() {
        if slot.is_none() {
            // Allocate physical pages
            let pages_needed = (size + 4095) / 4096;
            let phys_addr = allocate_page().ok_or("Out of memory")?;
            
            *slot = Some(DmaBuffer {
                phys_addr,
                size,
                metadata,
                in_use: true,
            });
            
            return Ok(i);
        }
    }
    
    Err("DMA buffer pool exhausted")
}

pub fn free_dma_buffer(handle: BufferHandle) -> Result<(), &'static str> {
    let mut buffers = DMA_BUFFERS.lock();
    
    if let Some(slot) = buffers.get_mut(handle) {
        if let Some(buffer) = slot {
            free_page(buffer.phys_addr);
            *slot = None;
            return Ok(());
        }
    }
    
    Err("Invalid buffer handle")
}

pub fn get_buffer_addr(handle: BufferHandle) -> Option<PhysAddr> {
    let buffers = DMA_BUFFERS.lock();
    buffers.get(handle)?.as_ref().map(|b| b.phys_addr)
}
