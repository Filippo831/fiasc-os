use core::arch::asm;

const PIC1_COMMAND: u16 = 0x20;
const PIC1_DATA: u16 = 0x21;

const PIC2_COMMAND: u16 = 0xA0;
const PIC2_DATA: u16 = 0xA1;

const RESTART_COMMAND: u8 = 0x11;

pub const PIC1_OFFSET: u8 = 0x20;
pub const PIC2_OFFSET: u8 = 0x28;

pub unsafe fn outb(_port: u16, _value: u8) {
    unsafe {
        asm!("out dx, al", in("dx") _port, in("al") _value, options(nomem, nostack, preserves_flags));
    }
}

pub unsafe fn inb(_port: u16) -> u8 {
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

        // outb(PIC1_DATA, mask1);
        // io_wait();
        // outb(PIC2_DATA, mask2);
        // io_wait();

        outb(PIC1_DATA, 0b1111_1100); // Bit 0 (Timer) and Bit 1 (Keyboard) = 0 (enabled)
        io_wait();
        outb(PIC2_DATA, 0b1111_1111); // All Slave IRQs masked for now
        io_wait();

        // Port 0x22 = IMCR select, 0x70 = select IMCR register
        // Port 0x23 = IMCR data, 0x00 = pass 8259 PIC directly to CPU
        outb(0x22, 0x70);
        outb(0x23, 0x00);
    }
}
pub fn init_pit(_hz: u32) {
    let divisor: u32 = 1_193_182 / _hz; // Base PIT frequency is ~1.193182 MHz
    unsafe {
        // 0x36 = Channel 0, lobyte/hibyte, Mode 3 (square wave generator)
        outb(0x43, 0x36);
        outb(0x40, (divisor & 0xFF) as u8); // low byte
        outb(0x40, ((divisor >> 8) & 0xFF) as u8); // high byte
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

const IA32_APIC_BASE_MSR: u32 = 0x1B;
const APIC_GLOBAL_ENABLE: u64 = 1 << 11;

unsafe fn rdmsr(msr: u32) -> u64 {
    let (low, high): (u32, u32);
    unsafe {
        asm!(
            "rdmsr",
            in("ecx") msr,
            out("eax") low,
            out("edx") high,
            options(nomem, nostack, preserves_flags),
        );
    }
    ((high as u64) << 32) | (low as u64)
}

unsafe fn wrmsr(msr: u32, value: u64) {
    let low = value as u32;
    let high = (value >> 32) as u32;
    unsafe {
        asm!(
            "wrmsr",
            in("ecx") msr,
            in("eax") low,
            in("edx") high,
            options(nomem, nostack, preserves_flags),
        );
    }
}

/// Disables the Local APIC so legacy 8259 PIC interrupts reach the CPU directly.
/// Note: on x86_64 this cannot be re-enabled in software without a CPU reset.
pub fn disable_local_apic() {
    unsafe {
        let base = rdmsr(IA32_APIC_BASE_MSR);
        wrmsr(IA32_APIC_BASE_MSR, base & !APIC_GLOBAL_ENABLE);
    }
}

