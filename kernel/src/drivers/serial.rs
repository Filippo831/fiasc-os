use core::{
    arch::asm,
    fmt::{Result, Write},
};
use spin::Mutex;

pub static SERIALPORT: Mutex<Option<SerialPort>> = Mutex::new(None);

pub fn init(_serial_port: SerialPort) {
    _serial_port.init();
    *SERIALPORT.lock() = Some(_serial_port);
}

pub struct SerialPort {
    port: u16,
}

impl SerialPort {
    pub fn new(_port: u16) -> Self {
        Self { port: _port }
    }

    pub fn init(&self) {
        unsafe {
            self.outb(self.port + 1, 0x00); // Disable interrupts
            self.outb(self.port + 3, 0x80); // Enable DLAB (set baud rate divisor)
            self.outb(self.port + 0, 0x03); // Divisor low byte (38400 baud)
            self.outb(self.port + 1, 0x00); // Divisor high byte
            self.outb(self.port + 3, 0x03); // 8 bits, no parity, one stop bit
            self.outb(self.port + 2, 0xC7); // Enable FIFO, clear them, 14-byte threshold
            self.outb(self.port + 4, 0x0B); // IRQs enabled, RTS/DSR set
        }
    }

    unsafe fn outb(&self, _port: u16, _value: u8) {
        unsafe {
            asm!("out dx, al", in("dx") _port, in("al") _value, options(nomem, nostack, preserves_flags));
        }
    }

    unsafe fn inb(&self, _port: u16) -> u8 {
        let value: u8;
        unsafe {
            asm!("in al, dx", out("al") value, in("dx") _port, options(nomem, nostack, preserves_flags));
        }
        value
    }

    fn is_transmit_empty(&self) -> bool {
        unsafe { self.inb(self.port + 5) & 0x20 != 0 }
    }

    pub fn write_byte(&self, _byte: u8) {
        while !self.is_transmit_empty() {}
        unsafe {
            self.outb(self.port, _byte);
        }
    }
}

impl Write for SerialPort {
    fn write_str(&mut self, _string: &str) -> Result {
        for c in _string.as_bytes() {
            self.write_byte(*c);
        }
        Ok(())
    }
}

pub fn without_interrupts<F, R>(f: F) -> R
where
    F: FnOnce() -> R,
{
    let flags: u64;
    unsafe {
        core::arch::asm!("pushfq; pop {}", out(reg) flags, options(nomem, preserves_flags));
        core::arch::asm!("cli", options(nomem, nostack));
    };

    let ret = f();

    if flags & (1 << 9) != 0 {
        unsafe {
            core::arch::asm!("sti", options(nomem, nostack));
        };
    }
    return ret;
}

#[doc(hidden)]
pub fn _print(args: core::fmt::Arguments) {
    without_interrupts(|| {
        use core::fmt::Write;
        if let Some(console) = SERIALPORT.lock().as_mut() {
            console.write_fmt(args).unwrap();
        }
    })
}
