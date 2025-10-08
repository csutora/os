#![no_std]

#[macro_export]
macro_rules! entry {
    ($path:path) => {
        #[unsafe(export_name = "_start_rust")]
        pub unsafe fn __start_rust() -> ! {
            // call the kernel entry function
            let f: fn() -> ! = $path;
            f()
        }
    };
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn reset() -> ! {

    unsafe extern "C" {
        // BSS section boundaries defined in linker script
        static mut __bss_start: u64;
        static mut __bss_end: u64;
    }

    // get raw pointers to BSS
    let mut bss_start_ptr: *mut u64 = core::ptr::addr_of_mut!(__bss_start);
    let     bss_end_ptr:   *mut u64 = core::ptr::addr_of_mut!(__bss_end);

    // zero out the BSS section
    while bss_start_ptr < bss_end_ptr {
        unsafe {
            core::ptr::write_volatile(bss_start_ptr, 0);
            bss_start_ptr = bss_start_ptr.add(1);
        }
    }

    // call the entry point defined by the entry! macro in the kernel code
    unsafe extern "Rust" { fn _start_rust() -> !; }
    unsafe { _start_rust(); }
}

// include the assembly boot code
core::arch::global_asm!(include_str!("boot_cores.s"));
