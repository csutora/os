use crate::gpio::*;
use crate::registers::*;
use core::fmt;

// PL011 UART0 on raspberry pi 4b
const PL011_UART0_BASE: usize = 0xFE20_1000;

// clock source for PL011 UARTs on raspberry pi 4b
const UART_CLOCK_HZ: u32 = 48_000_000;
const TARGET_BAUD: u32   = 115_200;

// PL011 register offsets
const UART_DR:      usize = 0x00; // data
const UART_RSR_ECR: usize = 0x04; // receive status / error clear
const UART_FR:      usize = 0x18; // flag
const UART_IBRD:    usize = 0x24; // integer baud divisor
const UART_FBRD:    usize = 0x28; // fractional baud divisor
const UART_LCRH:    usize = 0x2C; // line control
const UART_CR:      usize = 0x30; // control
const UART_IMSC:    usize = 0x38; // interrupt mask set/clear
const UART_ICR:     usize = 0x44; // interrupt clear

// UART_FR bits
const UART_FR_TXFE: u32 = 1 << 7; // TX FIFO empty
const UART_FR_RXFF: u32 = 1 << 6; // RX FIFO full
const UART_FR_TXFF: u32 = 1 << 5; // TX FIFO full
const UART_FR_RXFE: u32 = 1 << 4; // RX FIFO empty
const UART_FR_BUSY: u32 = 1 << 3; // UART busy (TX in progress)

// UART_LCRH bits
const UART_LCRH_FEN:       u32 = 1 << 4;              // enable FIFOs
const UART_LCRH_WLEN_8BIT: u32 = (1 << 5) | (1 << 6); // word length 8 bits

// UART_CR bits
const UART_CR_UARTEN: u32 = 1 << 0; // UART enable
const UART_CR_TXE:    u32 = 1 << 8; // TX enable
const UART_CR_RXE:    u32 = 1 << 9; // RX enable

#[inline]
fn delay_cycles(cycles: u32) {
    for _ in 0..cycles {
        core::hint::spin_loop();
    }
}

pub struct Uart {
    registers: RegisterBlock,
}

impl Uart {
    pub unsafe fn new() -> Self {
        Self {
            registers: unsafe { RegisterBlock::from_addr(PL011_UART0_BASE) },
        }
    }

    pub fn init(&self) {
        let gpio = unsafe { Gpio::new() };
        gpio.set_function(GpioPin::Gpio14, GpioFunction::Alt0); // TX
        gpio.set_function(GpioPin::Gpio15, GpioFunction::Alt0); // RX
        gpio.set_pull(GpioPin::Gpio14, GpioPull::None);
        gpio.set_pull(GpioPin::Gpio15, GpioPull::None);
        delay_cycles(150);

        // esoteric GPIO magic to bring the PL011 UART online (115200 8N1)
        unsafe {
            // disable UART before reconfiguring
            self.registers.write_u32(UART_CR, 0);

            // wait until not busy
            while (self.registers.read_u32(UART_FR) & UART_FR_BUSY) != 0 {
                core::hint::spin_loop();
            }

            // clear interrupts and sticky errors
            self.registers.write_u32(UART_ICR, 0x7FF); // clear all possible interrupt flags
            self.registers.write_u32(UART_RSR_ECR, 0);

            // set baud divisors using u64 to prevent overflow
            let clk   = UART_CLOCK_HZ as u64;
            let baud  = TARGET_BAUD as u64;
            let denom = 16 * baud;

            // integer part
            let ibrd = (clk / denom) as u32;

            // fractional part
            let remainder = clk % denom;
            let fbrd = (((remainder * 64) + (denom / 2)) / denom) as u32 & 0x3F; // 6 bits

            self.registers.write_u32(UART_IBRD, ibrd);
            self.registers.write_u32(UART_FBRD, fbrd);

            // line control: 8N1, enable FIFOs
            self.registers.write_u32(UART_LCRH, UART_LCRH_WLEN_8BIT | UART_LCRH_FEN);

            // disable interrupts (polling TX/RX in this driver)
            self.registers.write_u32(UART_IMSC, 0);

            // enable UART, TX, RX
            self.registers.write_u32(UART_CR, UART_CR_UARTEN | UART_CR_TXE | UART_CR_RXE);
        }

        delay_cycles(150);
    }

    #[inline]
    fn is_tx_fifo_full(&self) -> bool {
        unsafe { (self.registers.read_u32(UART_FR) & UART_FR_TXFF) != 0 }
    }

    #[inline]
    fn is_rx_fifo_empty(&self) -> bool {
        unsafe { (self.registers.read_u32(UART_FR) & UART_FR_RXFE) != 0 }
    }

    /// block until FIFO has space, then send one byte
    pub fn send_byte(&self, byte: u8) {
        while self.is_tx_fifo_full() {
            core::hint::spin_loop();
        }
        unsafe { self.registers.write_u32(UART_DR, byte as u32) };
    }

    /// block until a byte is available, then return it
    pub fn receive_byte(&self) -> u8 {
        while self.is_rx_fifo_empty() {
            core::hint::spin_loop();
        }
        unsafe { (self.registers.read_u32(UART_DR) & 0xFF) as u8 }
    }

    /// send a string; expands '\n' to "\r\n"
    pub fn send_string(&self, s: &str) {
        for byte in s.bytes() {
            if byte == b'\n' {
                self.send_byte(b'\r');
            }
            self.send_byte(byte);
        }
    }

    /// clear receive error flags (overrun, break, parity, framing)
    pub fn clear_receive_errors(&self) {
        unsafe { self.registers.write_u32(UART_RSR_ECR, 0) };
    }
}

// allow `write!(uart, "<message>")`
impl fmt::Write for Uart {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.send_string(s);
        Ok(())
    }
}
