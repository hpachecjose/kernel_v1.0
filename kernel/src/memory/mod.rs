//! Memory Management Subsystem
//! Provides physical/virtual memory allocation and DMA buffers (F-002)

use spin::Mutex;

mod physical;
mod virtual_mem;
mod dma;

pub use physical::{PhysAddr, allocate_page, free_page};
pub use virtual_mem::{VirtAddr, map_page, unmap_page, PageFlags};
pub use dma::{BufferHandle, BufferMetadata, allocate_dma_buffer, free_dma_buffer};

static MEMORY_INITIALIZED: Mutex<bool> = Mutex::new(false);

/// Initialize memory subsystem
pub fn init() {
    physical::init();
    virtual_mem::init();
    dma::init();
    
    *MEMORY_INITIALIZED.lock() = true;
}

pub fn is_initialized() -> bool {
    *MEMORY_INITIALIZED.lock()
}
