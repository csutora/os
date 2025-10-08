use crate::uart::Uart;
use core::fmt::Write; // needed for write!/writeln!

const PROMPT: &str = ":: ";
const BANNER: &str = "\natlas os\n(type 'help' for commands.)\r\n";

// input buffer size
const INPUT_BUFFER_SIZE: usize = 128;

// ansi escape code for clear screen and home cursor
const ANSI_CLEAR_SCREEN: &str = "\x1b[2J\x1b[H";

#[inline]
fn print_prompt(uart: &mut Uart) {
    uart.send_string(PROMPT);
}

/// REPL loop
pub fn run(uart: &mut Uart) -> ! {
    uart.send_string(BANNER);

    let mut buf = [0u8; INPUT_BUFFER_SIZE];
    let mut idx = 0usize;

    print_prompt(uart);

    loop {
        let b = uart.receive_byte();

        match b {
            b'\n' | b'\r' => {
                // echo CRLF
                uart.send_byte(b'\r');
                uart.send_byte(b'\n');

                if idx > 0 {
                    // SAFETY: only accept printable ASCII into the buffer.
                    let line = unsafe { core::str::from_utf8_unchecked(&buf[..idx]) };
                    process_command(line, uart);
                    idx = 0;
                }

                print_prompt(uart);
            }

            8 | 127 => {
                // backspace/delete
                if idx > 0 {
                    idx -= 1;
                    // erase last char on terminal: backspace, space, backspace
                    uart.send_byte(8);
                    uart.send_byte(b' ');
                    uart.send_byte(8);
                }
            }

            32..=126 => {
                // printable ASCII
                if idx < INPUT_BUFFER_SIZE - 1 {
                    buf[idx] = b;
                    idx += 1;
                    uart.send_byte(b);
                }
                // else: buffer full, ignore until newline
            }

            _ => {
                // ignore other control chars
            }
        }
    }
}

/// handle a single command line
pub fn process_command(line: &str, uart: &mut Uart) {
    let mut parts = line.split_whitespace();
    let Some(cmd) = parts.next() else { return };

    match cmd {
        "help" => {
            writeln!(uart, "available commands:").ok();
            writeln!(uart, "  help         - show this help message").ok();
            writeln!(uart, "  clear        - clear screen").ok();
            writeln!(uart, "  echo [args]  - print arguments back").ok();
        }

        "clear" => {
            uart.send_string(ANSI_CLEAR_SCREEN);
        }

        "echo" => {
            // print the remainder of the line after "echo "
            let args_start = line.find(' ').map_or(line.len(), |i| i + 1);
            let args = &line[args_start..];
            writeln!(uart, "{}", args).ok();
        }

        _ => {
            writeln!(uart, "unknown command: {}", cmd).ok();
            writeln!(uart, "type 'help' for available commands.").ok();
        }
    }
}
