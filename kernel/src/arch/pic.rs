use core::arch::asm;

const PIC1_COMMAND: u16 = 0x20;
const PIC1_DATA: u16 = 0x21;

const PIC2_COMMAND: u16 = 0xA0;
const PIC2_DATA: u16 = 0xA1;

const RESTART_COMMAND: u8 = 0x11;

pub const PIC1_OFFSET: u8 = 0x20;
pub const PIC2_OFFSET: u8 = 0x28;

unsafe fn outb(_port: u16, _value: u8) {
    unsafe {
        asm!("out dx, al", in("dx") _port, in("al") _value, options(nomem, nostack, preserves_flags));
    }
}

unsafe fn inb(_port: u16) -> u8 {
    let value: u8;
    unsafe {
        asm!("in al, dx", out("al") value, in("dx") _port, options(nomem, nostack, preserves_flags));
    }
    value
}

fn io_wait() {
    unsafe { outb(0x80, 0) };
}

pub fn init() {
    unsafe {
        let mask1 = inb(PIC1_DATA);
        let mask2 = inb(PIC2_DATA);

        outb(PIC1_COMMAND, RESTART_COMMAND);
        io_wait();
        outb(PIC2_COMMAND, RESTART_COMMAND);
        io_wait();

        outb(PIC1_DATA, PIC1_OFFSET);
        io_wait();
        outb(PIC2_DATA, PIC2_OFFSET);
        io_wait();

        outb(PIC1_DATA, 4);
        io_wait();
        outb(PIC2_DATA, 2);
        io_wait();

        outb(PIC1_DATA, 1);
        io_wait();
        outb(PIC2_DATA, 1);
        io_wait();

        outb(PIC1_DATA, mask1);
        io_wait();
        outb(PIC2_DATA, mask2);
        io_wait();

        outb(PIC1_DATA, 0b1111_1100); // Bit 0 (Timer) and Bit 1 (Keyboard) = 0 (enabled)
        outb(PIC2_DATA, 0b1111_1111); // All Slave IRQs masked for now
    }
}

pub fn end_of_interrupt(_vector: u8) {
    unsafe {
        if _vector >= PIC2_OFFSET {
            outb(PIC2_COMMAND, 0x20);
        }
        outb(PIC1_COMMAND, 0x20);
    }
}
