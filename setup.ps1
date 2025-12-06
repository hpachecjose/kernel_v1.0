# AI Kernel Setup Script for Windows
# Run with: .\setup.ps1

Write-Host "AI Kernel - Development Environment Setup" -ForegroundColor Cyan
Write-Host "==========================================" -ForegroundColor Cyan
Write-Host ""

# Check if running as Administrator
$isAdmin = ([Security.Principal.WindowsPrincipal] [Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)

if (-not $isAdmin) {
    Write-Host "WARNING: Not running as Administrator. Some installations may fail." -ForegroundColor Yellow
    Write-Host "Consider running: Start-Process powershell -Verb RunAs" -ForegroundColor Yellow
    Write-Host ""
}

# Check Rust
Write-Host "[1/5] Checking Rust installation..." -ForegroundColor Green
if (Get-Command rustup -ErrorAction SilentlyContinue) {
    Write-Host "  ✓ Rust found: $(rustc --version)" -ForegroundColor Green
    
    # Ensure nightly is installed
    Write-Host "  Installing nightly toolchain..." -ForegroundColor Yellow
    rustup toolchain install nightly
    rustup component add rust-src --toolchain nightly
    rustup component add llvm-tools --toolchain nightly
} else {
    Write-Host "  ✗ Rust not found!" -ForegroundColor Red
    Write-Host "  Install from: https://rustup.rs/" -ForegroundColor Yellow
    Write-Host "  Or run: winget install Rustlang.Rustup" -ForegroundColor Yellow
}

# Check NASM
Write-Host "[2/5] Checking NASM..." -ForegroundColor Green
if (Get-Command nasm -ErrorAction SilentlyContinue) {
    Write-Host "  ✓ NASM found: $(nasm -version)" -ForegroundColor Green
} else {
    Write-Host "  ✗ NASM not found!" -ForegroundColor Red
    Write-Host "  Install: winget install NASM.NASM" -ForegroundColor Yellow
    Write-Host "  Or download from: https://www.nasm.us/" -ForegroundColor Yellow
}

# Check Make
Write-Host "[3/5] Checking Make..." -ForegroundColor Green
if (Get-Command make -ErrorAction SilentlyContinue) {
    Write-Host "  ✓ Make found" -ForegroundColor Green
} else {
    Write-Host "  ✗ Make not found!" -ForegroundColor Red
    Write-Host "  Install via Chocolatey: choco install make" -ForegroundColor Yellow
    Write-Host "  Or use WSL" -ForegroundColor Yellow
}

# Check QEMU
Write-Host "[4/5] Checking QEMU..." -ForegroundColor Green
if (Get-Command qemu-system-x86_64 -ErrorAction SilentlyContinue) {
    Write-Host "  ✓ QEMU found" -ForegroundColor Green
} else {
    Write-Host "  ✗ QEMU not found (optional)" -ForegroundColor Yellow
    Write-Host "  Install: winget install QEMU.QEMU" -ForegroundColor Yellow
}

# Check GRUB (optional)
Write-Host "[5/5] Checking GRUB..." -ForegroundColor Green
if (Get-Command grub-mkrescue -ErrorAction SilentlyContinue) {
    Write-Host "  ✓ GRUB found" -ForegroundColor Green
} else {
    Write-Host "  ✗ GRUB not found (optional for ISO creation)" -ForegroundColor Yellow
    Write-Host "  Can build kernel without ISO using 'make build'" -ForegroundColor Yellow
}

Write-Host ""
Write-Host "==========================================" -ForegroundColor Cyan
Write-Host "Setup check complete!" -ForegroundColor Cyan
Write-Host ""
Write-Host "Next steps:" -ForegroundColor Green
Write-Host "  1. Install missing dependencies above" -ForegroundColor White
Write-Host "  2. Run: make build" -ForegroundColor White
Write-Host "  3. Run: make qemu" -ForegroundColor White
Write-Host ""
