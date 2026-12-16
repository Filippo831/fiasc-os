#![no_std]
#![no_main]

use core::arch::asm;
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
    let y_start_position: u64 = 400;
    let x_start_position: u64 = 400;

    assert!(BASE_REVISION.is_supported());
    let fb_request = FRAMEBUFFER_REQUEST
        .response()
        .expect("need a framebuffer")
        .framebuffers()
        .first()
        .expect("need a frame buffer");

    let fb: Framebuffer = Framebuffer::new(fb_request);

    let color = fb.pack_colors(255, 0, 0);
    fb.fill_rect(100, 400, 200, 400, color);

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
