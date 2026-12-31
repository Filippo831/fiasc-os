#![no_std]
#![no_main]
#![feature(abi_x86_interrupt)]

use core::arch::asm;
use kernel::console::Console;
use kernel::drivers::framebuffer::Framebuffer;
use kernel::drivers::serial::SerialPort;
use limine::BaseRevision;
use limine::{
    RequestsEndMarker, RequestsStartMarker,
    request::{FramebufferRequest, HhdmRequest, MemmapRequest},
};

#[used]
#[unsafe(link_section = ".requests_start_marker")]
static _START_MARKER: RequestsStartMarker = RequestsStartMarker::new();

#[used]
#[unsafe(link_section = ".requests")]
static BASE_REVISION: BaseRevision = BaseRevision::new();

#[used]
#[unsafe(link_section = ".requests")]
static FRAMEBUFFER_REQUEST: FramebufferRequest = FramebufferRequest::new();

#[used]
#[unsafe(link_section = ".requests")]
static HHDMREQUEST: HhdmRequest = HhdmRequest::new();

#[used]
#[unsafe(link_section = ".requests")]
static MEMMAPREQUEST: MemmapRequest = MemmapRequest::new();

#[used]
#[unsafe(link_section = ".requests_end_marker")]
static _END_MARKER: RequestsEndMarker = RequestsEndMarker::new();

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    assert!(BASE_REVISION.is_supported());
    let fb_request = FRAMEBUFFER_REQUEST
        .response()
        .expect("need a framebuffer")
        .framebuffers()
        .first()
        .expect("need a frame buffer");

    let fb: Framebuffer = Framebuffer::new(fb_request);

    let fg_color = fb.pack_colors(255, 255, 255);
    let bg_color = fb.pack_colors(0, 0, 0);

    let serial_port = SerialPort::new(0x3F8);
    kernel::drivers::serial::init(serial_port);

    kernel::serial_println!("ciao dalla macchina virtuale");

    let console = Console::new(fb, 0, 0, fg_color, bg_color);
    kernel::console::init(console);

    kernel::println!("Hello from {}!", "fiasc-os");

    kernel::arch::gdt::init();
    kernel::arch::idt::init();
    kernel::arch::pic::init();
    kernel::arch::pic::disable_local_apic();

    unsafe {
        core::arch::asm!("int3");
    }
    kernel::println!("It didn't crash!");

    kernel::arch::pic::init_pit(100);

    unsafe {
        core::arch::asm!("sti");
    }
    kernel::serial_println!("interrupt enabled");

    let memap_res = MEMMAPREQUEST.response().unwrap();

    loop {
        for entry in MEMMAPREQUEST.response().unwrap().entries() {
            kernel::serial_println!("base: {}", entry.base);
            kernel::serial_println!("length: {}", entry.length);
            kernel::serial_println!("entry_type: {}", entry.type_);
        }
        hlt_loop();
    }
}

fn hlt_loop() -> ! {
    loop {
        unsafe {
            asm!("hlt", options(nomem, nostack, preserves_flags));
        }
    }
}

#[panic_handler]
fn rust_panic(info: &core::panic::PanicInfo) -> ! {
    kernel::println!("\nKERNEL PANIC: {}", info);
    unsafe {
        asm!("cli", options(nomem, nostack, preserves_flags));
    }
    hlt_loop();
}
