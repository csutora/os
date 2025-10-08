#![no_std]
#![no_main]

mod registers;
mod gpio;
mod uart;
mod shell;

use uart::Uart;

raspberry_pi_4b_boot::entry!(kernel_entry);

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop { core::hint::spin_loop(); }
}

fn kernel_entry() -> ! {
    let mut uart = unsafe { Uart::new() };
    uart.init();

    // hand off to shell
    shell::run(&mut uart)
}
