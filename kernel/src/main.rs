#![no_std]
#![no_main]

use core::arch::asm;
use limine::BaseRevision;
use limine::framebuffer::Framebuffer;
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
    let fb = FRAMEBUFFER_REQUEST
        .response()
        .expect("need a framebuffer")
        .framebuffers()
        .first()
        .expect("need a frame buffer");

    let byte_offset: u64 =
        y_start_position * fb.pitch + x_start_position * (fb.bpp as u64 / 8 as u64);

    let pixel_ptr: *mut u32 = unsafe { fb.address().add(byte_offset as usize).cast::<u32>() };

    let r = 255;
    let g = 0;
    let b = 0;

    let color = (r << fb.red_mask_shift) | (g << fb.green_mask_shift) | (b << fb.blue_mask_shift);

    unsafe {
        core::ptr::write_volatile(pixel_ptr, color);
    }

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
