/* Linker script for AI Kernel - Higher Half Mapping */

ENTRY(_start)

SECTIONS
{
    /* Kernel loaded at 1MB physical, mapped to higher half */
    . = 0xFFFFFFFF80100000;
    
    .boot :
    {
        *(.multiboot)
        *(.boot)
    }
    
    .text ALIGN(4K) :
    {
        *(.text .text.*)
    }
    
    .rodata ALIGN(4K) :
    {
        *(.rodata .rodata.*)
    }
    
    .data ALIGN(4K) :
    {
        *(.data .data.*)
    }
    
    .bss ALIGN(4K) :
    {
        *(COMMON)
        *(.bss .bss.*)
    }
    
    /* Symbols for kernel bounds */
    _kernel_start = 0xFFFFFFFF80100000;
    _kernel_end = .;
}
