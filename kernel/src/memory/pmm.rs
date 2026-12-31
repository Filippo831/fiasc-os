use limine::{self, request::{MemmapRespData, Response}};

pub const MEM_SIZE: u64 = 4096;

pub struct BitmapPmm {
    bitmap: &'static mut [u8],
    hhdm_offset: u64,
    total_frames: u64,
    last_checked: u64,
}

impl BitmapPmm {
    pub fn new(_memmap_res: &Response<MemmapRespData>) {
                 
    }
}
