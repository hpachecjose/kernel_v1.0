# AI Kernel Build System

.PHONY: all clean build run qemu iso

# Tools
AS := nasm
LD := ld
CARGO := cargo

# Directories
BOOT_DIR := boot
KERNEL_DIR := kernel
BUILD_DIR := build
ISO_DIR := isofiles

# Files
BOOT_OBJ := $(BUILD_DIR)/boot.o
KERNEL_BIN := target/x86_64-unknown-none/debug/kernel
KERNEL_ISO := $(BUILD_DIR)/kernel.iso

all: $(KERNEL_ISO)

# Compile boot assembly
$(BOOT_OBJ): $(BOOT_DIR)/boot.S
	@mkdir -p $(BUILD_DIR)
	$(AS) -f elf64 $(BOOT_DIR)/boot.S -o $(BOOT_OBJ)

# Build Rust kernel
$(KERNEL_BIN): kernel/src/*.rs kernel/src/*/*.rs
	cd $(KERNEL_DIR) && $(CARGO) build

# Create bootable ISO
$(KERNEL_ISO): $(BOOT_OBJ) $(KERNEL_BIN)
	@mkdir -p $(ISO_DIR)/boot/grub
	@cp $(KERNEL_BIN) $(ISO_DIR)/boot/kernel.bin
	@echo 'set timeout=0' > $(ISO_DIR)/boot/grub/grub.cfg
	@echo 'set default=0' >> $(ISO_DIR)/boot/grub/grub.cfg
	@echo '' >> $(ISO_DIR)/boot/grub/grub.cfg
	@echo 'menuentry "AI Kernel" {' >> $(ISO_DIR)/boot/grub/grub.cfg
	@echo '    multiboot2 /boot/kernel.bin' >> $(ISO_DIR)/boot/grub/grub.cfg
	@echo '    boot' >> $(ISO_DIR)/boot/grub/grub.cfg
	@echo '}' >> $(ISO_DIR)/boot/grub/grub.cfg
	@grub-mkrescue -o $(KERNEL_ISO) $(ISO_DIR) 2>/dev/null || \
		echo "Warning: grub-mkrescue not found. ISO not created."

# Build without ISO
build: $(KERNEL_BIN)

# Run in QEMU
qemu: build
	qemu-system-x86_64 -kernel $(KERNEL_BIN) -serial stdio -display gtk

# Run ISO in QEMU
run: $(KERNEL_ISO)
	qemu-system-x86_64 -cdrom $(KERNEL_ISO) -serial stdio

# Clean build artifacts
clean:
	rm -rf $(BUILD_DIR) $(ISO_DIR)
	cd $(KERNEL_DIR) && $(CARGO) clean

# Help
help:
	@echo "AI Kernel Build System"
	@echo ""
	@echo "Targets:"
	@echo "  all      - Build kernel ISO (default)"
	@echo "  build    - Build kernel binary only"
	@echo "  qemu     - Run kernel in QEMU (direct boot)"
	@echo "  run      - Run kernel ISO in QEMU"
	@echo "  clean    - Remove build artifacts"
	@echo "  help     - Show this help"
	@echo ""
	@echo "Requirements:"
	@echo "  - Rust nightly (rustup)"
	@echo "  - NASM assembler"
	@echo "  - QEMU (qemu-system-x86_64)"
	@echo "  - GRUB (grub-mkrescue, optional for ISO)"
