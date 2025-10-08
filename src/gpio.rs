use crate::registers::RegisterBlock;

// base address for GPIO peripherals on BCM2711 (raspberry pi 4b)
const GPIO_BASE: usize = 0xFE20_0000; // Physical address

// GPIO register offsets
const GPFSEL0: usize = 0x00; // function select 0 (pins 0-9)
const GPSET0: usize  = 0x1C; // set output 0 (pins 0-31)
const GPCLR0: usize  = 0x28; // clear output 0 (pins 0-31)
const GPLEV0: usize  = 0x34; // read level 0 (pins 0-31)

// BCM2711 pull-up/down registers
const GPPUPPDN0: usize = 0xE4; // pull-up/down enable for pins 0-15
const GPPUPPDN1: usize = 0xE8; // pull-up/down enable for pins 16-31
const GPPUPPDN2: usize = 0xEC; // pull-up/down enable for pins 32-47
const GPPUPPDN3: usize = 0xF0; // pull-up/down enable for pins 48-57

#[inline]
fn delay_cycles(cycles: u32) {
    for _ in 0..cycles {
        core::hint::spin_loop();
    }
}

#[derive(Copy, Clone)]
#[repr(u32)]
pub enum GpioPin {
    // extend as needed
    Gpio14 = 14, // default UART TX
    Gpio15 = 15, // default UART RX
    ActLed = 42, // activity LED
}

#[derive(Copy, Clone)]
#[repr(u32)]
pub enum GpioFunction {
    Input  = 0b000,
    Output = 0b001,
    Alt0   = 0b100, // PL011 UART0 on 14/15
    Alt1   = 0b101,
    Alt2   = 0b110,
    Alt3   = 0b111,
    Alt4   = 0b011,
    Alt5   = 0b010,
}

#[derive(Copy, Clone)]
#[repr(u32)]
pub enum GpioPull {
    None = 0b00,
    Up   = 0b01,
    Down = 0b10,
}

pub struct Gpio {
    registers: RegisterBlock,
}

impl Gpio {
    /// create a GPIO view at the fixed MMIO base
    pub unsafe fn new() -> Self {
        Self {
            registers: unsafe { RegisterBlock::from_addr(GPIO_BASE) },
        }
    }

    /// set the function of a GPIO pin (input, output, alternate function)
    pub fn set_function(&self, pin: GpioPin, function: GpioFunction) {
        let pin_num    = pin as u32;
        let reg_index  = (pin_num / 10) as usize;   // 10 pins per GPFSEL register
        let bit_shift  = (pin_num % 10) * 3;        // 3 bits per pin
        let reg_offset = GPFSEL0 + reg_index * 4;

        unsafe {
            let mut val = self.registers.read_u32(reg_offset);
            val &= !(0b111 << bit_shift);           // clear existing bits
            val |=  (function as u32) << bit_shift; // set new function
            self.registers.write_u32(reg_offset, val);
        }
    }

    /// set the pull-up/down state for a GPIO pin
    pub fn set_pull(&self, pin: GpioPin, pull: GpioPull) {
        let pin_num    = pin as u32;
        let reg_index  = (pin_num / 16) as usize;   // 16 pins per reg
        let bit_shift  = (pin_num % 16) * 2;        // 2 bits per pin
        let reg_offset = match reg_index {          // 4 regs
            0 => GPPUPPDN0,
            1 => GPPUPPDN1,
            2 => GPPUPPDN2,
            _ => GPPUPPDN3,
        };

        unsafe {
            let mut val = self.registers.read_u32(reg_offset);
            val &= !(0b11 << bit_shift);
            val |=  (pull as u32) << bit_shift;
            self.registers.write_u32(reg_offset, val);

            // datasheet suggests a short settling time
            delay_cycles(150);
        };
    }

    /// set a GPIO pin high (1)
    pub fn set_high(&self, pin: GpioPin) {
        let pin_num    = pin as u32;
        let reg_index  = (pin_num / 32) as usize; // 32 pins per GPSET/GPCLR register
        let bit        = pin_num % 32;
        let reg_offset = GPSET0 + reg_index * 4;

        unsafe {
            self.registers.write_u32(reg_offset, 1u32 << bit);
        };
    }

    /// set a GPIO pin low (0)
    pub fn set_low(&self, pin: GpioPin) {
        let pin_num    = pin as u32;
        let reg_index  = (pin_num / 32) as usize;
        let bit        = pin_num % 32;
        let reg_offset = GPCLR0 + reg_index * 4;

        unsafe {
            self.registers.write_u32(reg_offset, 1u32 << bit);
        };
    }

    /// read the current level of a GPIO pin (true for high, false for low)
    pub fn read(&self, pin: GpioPin) -> bool {
        let pin_num    = pin as u32;
        let reg_index  = (pin_num / 32) as usize; // 32 pins per GPLEV register
        let bit        = pin_num % 32;
        let reg_offset = GPLEV0 + reg_index * 4;

        unsafe {
            (self.registers.read_u32(reg_offset) & (1u32 << bit)) != 0
        }
    }
}
