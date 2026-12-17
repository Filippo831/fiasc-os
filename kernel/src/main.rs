#![no_std]
#![no_main]

use core::arch::asm;
use core::fmt::Write;
use kernel::console::Console;
use kernel::drivers::framebuffer::Framebuffer;
use limine::BaseRevision;
use limine::{RequestsEndMarker, RequestsStartMarker, request::FramebufferRequest};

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

    let mut fb: Framebuffer = Framebuffer::new(fb_request);

    let fg_color = fb.pack_colors(255, 255, 255);
    let bg_color = fb.pack_colors(0, 0, 0);

    let mut console: Console = Console::new(fb, 0, 0, fg_color, bg_color);

    writeln!(console, "Hello from fiasc-os!").unwrap();

    hlt_loop();
}

fn hlt_loop() -> ! {
    loop {
        unsafe {
            asm!("hlt", options(nomem, nostack, preserves_flags));
        }
    }
}

#[panic_handler]
fn rust_panic(_info: &core::panic::PanicInfo) -> ! {
    // Disable interrupts (`cli`) and halt forever on panic.
    unsafe {
        asm!("cli", options(nomem, nostack, preserves_flags));
    }
    hlt_loop();
}
