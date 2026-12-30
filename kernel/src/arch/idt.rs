use core::arch::asm;

use spin::Mutex;

use crate::drivers::keyboard::decode_scancode;

#[derive(Clone, Copy)]
#[repr(C, packed)]
struct InterruptDescriptor64 {
    offset_1: u16,
    selector: u16,
    ist: u8,
    type_attributes: u8,
    offset_2: u16,
    offset_3: u32,
    zero: u32,
}

impl InterruptDescriptor64 {
    pub const fn missing() -> Self {
        Self {
            offset_1: 0,
            selector: 0,
            ist: 0,
            type_attributes: 0,
            offset_2: 0,
            offset_3: 0,
            zero: 0,
        }
    }
    pub fn set_handler(&mut self, _handler_addr: u64, _ist: u8) {
        self.offset_1 = (_handler_addr & 0xffff) as u16;
        self.selector = super::gdt::KERNEL_CODE_SELECTOR;
        self.ist = _ist & 0x7;
        self.type_attributes = 0x8e;
        self.offset_2 = ((_handler_addr >> 16) & 0xffff) as u16;
        self.offset_3 = ((_handler_addr >> 32) & 0xffffffff) as u32;
        self.zero = 0;
    }
}

#[repr(C, align(16))]
pub struct Idt {
    entries: [InterruptDescriptor64; 256],
}

impl Idt {
    pub const fn new() -> Self {
        Self {
            entries: [InterruptDescriptor64::missing(); 256],
        }
    }
    pub fn init(&mut self) {
        self.entries[3].set_handler(breakpoint_handler as *const () as u64, 0);
        self.entries[8].set_handler(double_fault_handler as *const () as u64, 1);
        self.entries[32].set_handler(timer_interrupt_handler as *const () as u64, 0);
        self.entries[33].set_handler(keyboard_interrupt_handler as *const () as u64, 0);

        let idtr = super::gdt::DescriptorTablePointer {
            limit: (core::mem::size_of::<Idt>() - 1) as u16,
            base: self as *const Self as u64,
        };

        unsafe {
            core::arch::asm!(
                "lidt [{}]",
                in(reg) &idtr,
                options(readonly, nostack, preserves_flags),
            );
        }
    }
}

unsafe fn inb(_port: u16) -> u8 {
    let value: u8;
    unsafe {
        asm!("in al, dx", out("al") value, in("dx") _port, options(nomem, nostack, preserves_flags));
    }
    value
}

#[derive(Debug)]
#[repr(C)]
pub struct InterruptStackFrame {
    pub instruction_pointer: u64,
    pub code_segment: u64,
    pub cpu_flags: u64,
    pub stack_pointer: u64,
    pub stack_segment: u64,
}

extern "x86-interrupt" fn breakpoint_handler(_stack_frame: InterruptStackFrame) {
    crate::println!("EXCEPTION: BREAKPOINT\n{:#?}", _stack_frame);
}

extern "x86-interrupt" fn double_fault_handler(
    _stack_frame: InterruptStackFrame,
    _error_code: u64,
) -> ! {
    panic!(
        "EXCEPTION: DOUBLE FAULT (code {})\n{:#?}",
        _error_code, _stack_frame
    );
}

extern "x86-interrupt" fn timer_interrupt_handler(_stack_frame: InterruptStackFrame) {
    super::pic::end_of_interrupt(super::pic::PIC1_OFFSET);
}

extern "x86-interrupt" fn keyboard_interrupt_handler(_stack_frame: InterruptStackFrame) {
    let scancode: u8 = unsafe { inb(0x60) };
    if let Some(character) = decode_scancode(scancode) {
        crate::serial_println!("{}", character);
    }
    super::pic::end_of_interrupt(super::pic::PIC1_OFFSET + 1);
}

static IDT: spin::Mutex<Idt> = spin::Mutex::new(Idt::new());
pub fn init() {
    IDT.lock().init();
}
