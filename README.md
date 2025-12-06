# AI-Integrated Microkernel OS

**Version:** 0.1.0 (MVP)  
**Architecture:** x86-64  
**Language:** Rust + Assembly  
**Status:** Early Development

## Overview

This is an experimental microkernel operating system designed to natively support AI workloads and multimodal computing. The kernel provides primitives for secure, efficient AI model execution with hardware acceleration while maintaining isolation, privacy, and real-time performance.

## Features (MVP)

- ✅ **Microkernel Architecture**: Minimal kernel with user-space services
- ✅ **Memory Management**: Physical/virtual memory with DMA buffers
- ✅ **Zero-Copy IPC**: Efficient inter-process communication
- ✅ **CPU Scheduling**: Priority-based round-robin scheduler
- ✅ **AI Acceleration API**: Prototype GPU/NPU manager
- ✅ **Multimodal Buffers**: DMA buffers with metadata for audio/video/sensor data

## Requirements

### Build Tools
- **Rust**: Nightly toolchain (automatically configured)
- **NASM**: Assembler for boot code
- **Make**: Build orchestration
- **QEMU**: x86-64 emulator for testing (optional but recommended)
- **GRUB**: For creating bootable ISO (optional)

### Installation (Windows)

```powershell
# Install Rust
winget install Rustlang.Rustup

# Install NASM
winget install NASM.NASM

# Install QEMU (optional)
winget install QEMU.QEMU

# Install Make (via Chocolatey)
choco install make
```

## Building

```bash
# Build kernel binary
make build

# Build bootable ISO
make all

# Build and run in QEMU
make qemu
```

## Running

### QEMU (Recommended)
```bash
make qemu
```

Expected output:
```
AI Kernel v0.1.0
Initializing...

[MEM] Initializing memory manager...
[MEM] Memory manager initialized
[SCHED] Initializing scheduler...
[SCHED] Scheduler initialized
[IPC] Initializing IPC subsystem...
[IPC] IPC initialized
[ACCEL] Initializing accelerator manager...
[ACCEL] Accelerator manager initialized

[OK] Kernel initialization complete!
[INFO] Entering main loop...
```

### Real Hardware (Advanced)
1. Write ISO to USB: `dd if=build/kernel.iso of=/dev/sdX`
2. Boot from USB
3. **Warning**: Early stage, may not work on all hardware

## Project Structure

```
kernel_v1.0/
├── boot/               # Bootloader
│   ├── boot.S         # Multiboot2 + long mode transition
│   └── linker.ld      # Kernel memory layout
├── kernel/            # Rust kernel
│   └── src/
│       ├── main.rs    # Entry point
│       ├── vga.rs     # Debug output
│       ├── memory/    # Memory management
│       ├── scheduler/ # CPU scheduling
│       ├── ipc/       # Inter-process communication
│       └── accel/     # Accelerator manager
├── Makefile           # Build system
└── Cargo.toml         # Rust workspace
```

## Architecture

See [architecture_diagram.md](architecture_diagram.md) for component diagrams.

### Key Components

1. **Boot System**: Multiboot2 → Long Mode → Rust kernel_main
2. **Memory Manager**: Physical allocator + Virtual memory + DMA buffers
3. **Scheduler**: Round-robin with 3 priority levels
4. **IPC**: Message passing with zero-copy buffer handles
5. **Accelerator Manager**: Device registration and scheduling (mock in MVP)

## Development

### Code Organization
- **Kernel**: `#![no_std]` Rust for safety and performance
- **Boot**: Assembly for hardware initialization
- **Dependencies**: Minimal (`spin`, `bitflags`, `x86_64` crate)

### Testing
```bash
# Run in QEMU with debug output
make qemu

# Clean build
make clean && make qemu
```

### Adding Features
1. Implement in `kernel/src/<subsystem>/`
2. Add initialization to `kernel/src/main.rs`
3. Update documentation

## Performance Targets

| Metric | Target | Current |
|--------|--------|---------|
| Boot time | <10s | TBD |
| IPC latency | <20µs | ~50µs (MVP) |
| DMA buffer alloc | <50µs | ~10µs |
| Context switch | <10µs | Not impl. |

## Roadmap

**MVP (Current)**: Boot + Core subsystems + Prototypes  
**R1 (6-12mo)**: Real GPU/NPU drivers, TEE, SDK  
**R2 (12-24mo)**: Security hardening, Performance optimization  

See [backlog.md](backlog.md) for detailed roadmap.

## Documentation

- [SRS.md](SRS.md) - Software Requirements Specification
- [architecture_diagram.md](architecture_diagram.md) - System architecture
- [implementation_plan.md](implementation_plan.md) - Implementation details
- [backlog.md](backlog.md) - Development backlog

## Contributing

This is an experimental project. Contributions welcome for:
- Bug fixes
- Performance improvements
- Documentation
- Testing on different hardware

## License

Educational/Research project. License TBD.

## Safety & Security

⚠️ **WARNING**: This is experimental kernel code. Do not use in production.

- Memory safety via Rust
- Capability-based access control (partially implemented)
- Isolation between components
- No network stack (future work)

## Known Limitations (MVP)

- ❌ No real GPU/NPU drivers (simulator only)
- ❌ No TEE integration
- ❌ No context switching implemented
- ❌ No file system
- ❌ No network stack
- ❌ Limited error handling
- ❌ x86-64 only (no ARM64 yet)

## Support

For questions or issues, refer to implementation documentation or create an issue.

---

**Built with ❤️ for AI-native computing**
