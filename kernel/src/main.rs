#![no_std]
#![no_main]
#![feature(abi_x86_interrupt)]

use core::panic::PanicInfo;

mod vga;
mod memory;
mod scheduler;
mod ipc;
mod accel;

/// Kernel entry point called from boot.S
#[no_mangle]
pub extern "C" fn kernel_main() -> ! {
    // Clear screen
    vga::clear_screen();
    vga::print_str("AI Kernel v0.1.0\n");
    vga::print_str("Initializing...\n\n");
    
    // Initialize memory subsystem
    vga::print_str("[MEM] Initializing memory manager...\n");
    memory::init();
    vga::print_str("[MEM] Memory manager initialized\n");
    
    // Initialize scheduler
    vga::print_str("[SCHED] Initializing scheduler...\n");
    scheduler::init();
    vga::print_str("[SCHED] Scheduler initialized\n");
    
    // Initialize IPC
    vga::print_str("[IPC] Initializing IPC subsystem...\n");
    ipc::init();
    vga::print_str("[IPC] IPC initialized\n");
    
    // Initialize accelerator manager
    vga::print_str("[ACCEL] Initializing accelerator manager...\n");
    accel::init();
    vga::print_str("[ACCEL] Accelerator manager initialized\n");
    
    vga::print_str("\n[OK] Kernel initialization complete!\n");
    vga::print_str("[INFO] Entering main loop...\n");
    
    // Main kernel loop
    loop {
        // In a real kernel, this would be the idle task
        x86_64::instructions::hlt();
    }
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    vga::print_str("\n[PANIC] ");
    if let Some(location) = info.location() {
        vga::print_str("at ");
        vga::print_str(location.file());
        vga::print_str(":");
        // Would print line number here
    }
    if let Some(message) = info.message() {
        vga::print_str(" - ");
        // Would print message here
    }
    
    loop {
        x86_64::instructions::hlt();
    }
}
