//! VGA text mode driver for early kernel output

use core::fmt;
use spin::Mutex;

const VGA_BUFFER: *mut u8 = 0xFFFFFFFF800B8000 as *mut u8;
const VGA_WIDTH: usize = 80;
const VGA_HEIGHT: usize = 25;
const VGA_COLOR: u8 = 0x0F; // White on black

static WRITER: Mutex<Writer> = Mutex::new(Writer {
    column: 0,
    row: 0,
});

struct Writer {
    column: usize,
    row: usize,
}

impl Writer {
    fn write_byte(&mut self, byte: u8) {
        match byte {
            b'\n' => self.new_line(),
            byte => {
                if self.column >= VGA_WIDTH {
                    self.new_line();
                }
                
                let offset = (self.row * VGA_WIDTH + self.column) * 2;
                unsafe {
                    VGA_BUFFER.add(offset).write_volatile(byte);
                    VGA_BUFFER.add(offset + 1).write_volatile(VGA_COLOR);
                }
                self.column += 1;
            }
        }
    }
    
    fn write_str(&mut self, s: &str) {
        for byte in s.bytes() {
            self.write_byte(byte);
        }
    }
    
    fn new_line(&mut self) {
        self.row += 1;
        self.column = 0;
        
        if self.row >= VGA_HEIGHT {
            // Scroll up
            unsafe {
                core::ptr::copy(
                    VGA_BUFFER.add(VGA_WIDTH * 2),
                    VGA_BUFFER,
                    (VGA_HEIGHT - 1) * VGA_WIDTH * 2
                );
                
                // Clear last line
                let last_line = VGA_BUFFER.add((VGA_HEIGHT - 1) * VGA_WIDTH * 2);
                for i in 0..VGA_WIDTH {
                    last_line.add(i * 2).write_volatile(b' ');
                    last_line.add(i * 2 + 1).write_volatile(VGA_COLOR);
                }
            }
            self.row = VGA_HEIGHT - 1;
        }
    }
    
    fn clear(&mut self) {
        for row in 0..VGA_HEIGHT {
            for col in 0..VGA_WIDTH {
                let offset = (row * VGA_WIDTH + col) * 2;
                unsafe {
                    VGA_BUFFER.add(offset).write_volatile(b' ');
                    VGA_BUFFER.add(offset + 1).write_volatile(VGA_COLOR);
                }
            }
        }
        self.row = 0;
        self.column = 0;
    }
}

pub fn print_str(s: &str) {
    WRITER.lock().write_str(s);
}

pub fn clear_screen() {
    WRITER.lock().clear();
}
