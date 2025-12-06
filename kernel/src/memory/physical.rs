//! Physical Memory Allocator
//! Simple bitmap-based allocator for MVP

use spin::Mutex;

pub type PhysAddr = usize;

const PAGE_SIZE: usize = 4096;
const MAX_PAGES: usize = 1024 * 256; // 1GB of RAM
const BITMAP_SIZE: usize = MAX_PAGES / 8;

static ALLOCATOR: Mutex<PhysicalAllocator> = Mutex::new(PhysicalAllocator {
    bitmap: [0u8; BITMAP_SIZE],
    next_page: 256, // Start after first 1MB
});

struct PhysicalAllocator {
    bitmap: [u8; BITMAP_SIZE],
    next_page: usize,
}

impl PhysicalAllocator {
    fn allocate(&mut self) -> Option<PhysAddr> {
        // Simple first-fit allocation
        for i in self.next_page..MAX_PAGES {
            let byte_idx = i / 8;
            let bit_idx = i % 8;
            
            if self.bitmap[byte_idx] & (1 << bit_idx) == 0 {
                // Page is free
                self.bitmap[byte_idx] |= 1 << bit_idx;
                self.next_page = i + 1;
                return Some(i * PAGE_SIZE);
            }
        }
        None
    }
    
    fn free(&mut self, addr: PhysAddr) {
        let page = addr / PAGE_SIZE;
        if page < MAX_PAGES {
            let byte_idx = page / 8;
            let bit_idx = page % 8;
            self.bitmap[byte_idx] &= !(1 << bit_idx);
            
            if page < self.next_page {
                self.next_page = page;
            }
        }
    }
}

pub fn init() {
    // Mark first 1MB as used (kernel, VGA, etc)
    let mut allocator = ALLOCATOR.lock();
    for i in 0..256 {
        let byte_idx = i / 8;
        let bit_idx = i % 8;
        allocator.bitmap[byte_idx] |= 1 << bit_idx;
    }
}

pub fn allocate_page() -> Option<PhysAddr> {
    ALLOCATOR.lock().allocate()
}

pub fn free_page(addr: PhysAddr) {
    ALLOCATOR.lock().free(addr)
}
