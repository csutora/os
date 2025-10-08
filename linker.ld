SECTIONS
{
    . = 0x80000; /* Kernel load address for AArch64 */

    .text.boot : {
        KEEP(*(.text.boot))
    }

    .text : ALIGN(8) {
        *(.text .text.*)
    }

    .rodata : ALIGN(8) {
        *(.rodata .rodata.*)
    }

    .data : ALIGN(8) {
        *(.data .data.*)
    }

    .bss : ALIGN(8) {
        __bss_start = .;
        *(.bss .bss.*)
        *(COMMON)
        . = ALIGN(8);
        __bss_end = .;
    }

    . = ALIGN(16);
    . = . + 0x4000; /* 16KB stack */
    stack_top = .;

    __bss_size = (__bss_end - __bss_start) >> 3;

    /DISCARD/ : {
        *(.comment)
        *(.gnu*)
        *(.note*)
        *(.eh_frame*)
    }
}
