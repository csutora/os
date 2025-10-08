// based on https://www.rpi4os.com/part1-bootstrapping/

.section ".text.boot"  // ensure this is at the start
.global _start         // entry point for the linker

_start:
    // only proceed on the primary core (core 0)
    mrs     x1, mpidr_el1
    and     x1, x1, #3      // check CPU ID bits
    cbz     x1, 2f          // if zero, jump to core 0 setup
    // non-primary core: loop infinitely waiting for events
1:  wfe
    b       1b

2:  // primary core setup
    // set stack pointer to the top of the stack area defined in linker script
    ldr     x1, =stack_top
    mov     sp, x1

    // jump to the Rust reset handler (which clears BSS and calls Rust main)
    bl      reset

    // should never return from reset, but loop just in case
    b       1b
