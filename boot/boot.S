/* AI Kernel Bootloader - x86-64 Multiboot2 */

.set MAGIC,    0xe85250d6
.set ARCH,     0
.set LENGTH,   (header_end - header_start)
.set CHECKSUM, -(MAGIC + ARCH + LENGTH)

.section .multiboot
.align 8
header_start:
    .long MAGIC
    .long ARCH
    .long LENGTH
    .long CHECKSUM
    
    /* End tag */
    .short 0
    .short 0
    .long 8
header_end:

.section .boot
.code32
.global _start
_start:
    /* Disable interrupts */
    cli
    
    /* Save multiboot info */
    movl %ebx, multiboot_info_ptr - 0xFFFFFFFF80000000
    
    /* Setup initial page tables */
    /* Map first 2MB identity mapped */
    movl $boot_page_table_l1 - 0xFFFFFFFF80000000, %edi
    movl $0x00000083, %eax  /* Present, writable, huge page */
    movl %eax, (%edi)
    
    /* Map kernel at higher half */
    movl $boot_page_table_l1 - 0xFFFFFFFF80000000, %edi
    addl $((511 * 8)), %edi  /* Last entry for higher half */
    movl $0x00000083, %eax
    movl %eax, (%edi)
    
    /* Point L2 to L1 */
    movl $boot_page_table_l2 - 0xFFFFFFFF80000000, %edi
    movl $boot_page_table_l1 - 0xFFFFFFFF80000000, %eax
    orl $0x3, %eax  /* Present, writable */
    movl %eax, (%edi)
    movl %eax, 511*8(%edi)  /* Higher half entry */
    
    /* Point L3 to L2 */
    movl $boot_page_table_l3 - 0xFFFFFFFF80000000, %edi
    movl $boot_page_table_l2 - 0xFFFFFFFF80000000, %eax
    orl $0x3, %eax
    movl %eax, (%edi)
    movl %eax, 510*8(%edi)  /* Higher half entry */
    
    /* Point L4 to L3 */
    movl $boot_page_table_l4 - 0xFFFFFFFF80000000, %edi
    movl $boot_page_table_l3 - 0xFFFFFFFF80000000, %eax
    orl $0x3, %eax
    movl %eax, (%edi)
    movl %eax, 511*8(%edi)  /* Higher half entry */
    
    /* Load P4 to CR3 */
    movl $boot_page_table_l4 - 0xFFFFFFFF80000000, %eax
    movl %eax, %cr3
    
    /* Enable PAE */
    movl %cr4, %eax
    orl $(1 << 5), %eax
    movl %eax, %cr4
    
    /* Enable long mode */
    movl $0xC0000080, %ecx
    rdmsr
    orl $(1 << 8), %eax
    wrmsr
    
    /* Enable paging */
    movl %cr0, %eax
    orl $(1 << 31), %eax
    movl %eax, %cr0
    
    /* Load 64-bit GDT */
    lgdt (gdt64_pointer - 0xFFFFFFFF80000000)
    
    /* Far jump to 64-bit code */
    ljmp $0x08, $(long_mode_start - 0xFFFFFFFF80000000)

.code64
long_mode_start:
    /* Setup segment registers */
    movw $0x10, %ax
    movw %ax, %ds
    movw %ax, %es
    movw %ax, %fs
    movw %ax, %gs
    movw %ax, %ss
    
    /* Setup stack */
    movq $stack_top, %rsp
    
    /* Jump to higher half */
    movabs $higher_half_start, %rax
    jmp *%rax

higher_half_start:
    /* Call Rust kernel_main */
    extern kernel_main
    call kernel_main
    
    /* Halt if kernel returns */
hang:
    cli
    hlt
    jmp hang

.section .data
.align 4096
boot_page_table_l4:
    .skip 4096
boot_page_table_l3:
    .skip 4096
boot_page_table_l2:
    .skip 4096
boot_page_table_l1:
    .skip 4096

.align 16
gdt64:
    .quad 0x0000000000000000  /* Null descriptor */
    .quad 0x00AF9A000000FFFF  /* Code segment */
    .quad 0x00AF92000000FFFF  /* Data segment */
gdt64_end:

gdt64_pointer:
    .word gdt64_end - gdt64 - 1
    .quad gdt64 - 0xFFFFFFFF80000000

.section .bss
.align 16
stack_bottom:
    .skip 16384  /* 16KB stack */
stack_top:

multiboot_info_ptr:
    .skip 8
