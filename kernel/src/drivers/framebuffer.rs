use limine;

pub struct Framebuffer {
    pub address: *mut u8,
    pub width: usize,
    pub height: usize,
    pub pitch: usize,
    pub bpp: usize,
    pub memory_model: u8,
    pub red_mask_size: u8,
    pub red_mask_shift: u8,
    pub green_mask_size: u8,
    pub green_mask_shift: u8,
    pub blue_mask_size: u8,
    pub blue_mask_shift: u8,
}

impl Framebuffer {
    pub fn new(_fb: &limine::framebuffer::Framebuffer) -> Self {
        Self {
            address: _fb.address().cast::<u8>(),
            width: _fb.width as usize,
            height: _fb.height as usize,
            pitch: _fb.pitch as usize,
            bpp: _fb.bpp as usize,
            memory_model: _fb.memory_model,
            red_mask_size: _fb.red_mask_size,
            red_mask_shift: _fb.red_mask_shift,
            green_mask_size: _fb.green_mask_size,
            green_mask_shift: _fb.green_mask_shift,
            blue_mask_size: _fb.blue_mask_size,
            blue_mask_shift: _fb.blue_mask_shift,
        }
    }

    pub fn get_width(&self) -> usize {
        return self.width;
    }

    pub fn get_height(&self) -> usize {
        return self.height;
    }

    pub fn pack_colors(&self, _r: u8, _g: u8, _b: u8) -> u32 {
        return ((_r as u32) << self.red_mask_shift)
            | ((_g  as u32) << self.green_mask_shift)
            | ((_b  as u32) << self.blue_mask_shift);
    }

    pub fn put_pixel(&self, _x_position: usize, _y_position: usize, _color: u32) {
        // check if the selected position is in bounds
        if (_x_position < self.width) && (_y_position < self.height) {
            let byte_displacement: usize = _y_position * self.pitch + _x_position * (self.bpp / 8);

            let pixel_position: *mut u32 =
                unsafe { self.address.add(byte_displacement).cast::<u32>() };

            unsafe {
                core::ptr::write_volatile(pixel_position, _color);
            }
        }
    }

    pub fn fill_rect(
        &self,
        _left_x: usize,
        _right_x: usize,
        _top_y: usize,
        _bottom_y: usize,
        _color: u32,
    ) {
        for y in _top_y.._bottom_y {
            for x in _left_x.._right_x {
                self.put_pixel(x, y, _color);
            }
        }
    }

    pub fn clear(&self, _color: u32) {
        self.fill_rect(0, self.width, 0, self.height, _color);
    }

    pub fn scroll_up(&mut self, _rows: usize, _bg_color: u32) {
        if _rows >= self.height {
            self.clear(_bg_color);
            return;
        }

        let new_position: *mut u8 = self.address.cast::<u8>();

        let prev_position: *mut u8 =
            unsafe { self.address.add((_rows) * self.pitch).cast::<u8>() };

        let count = (self.height - _rows) * self.pitch;

        unsafe {
            core::ptr::copy(prev_position, new_position, count);
        }

        // overrite the copied pixels
        self.fill_rect(
            0,
            self.width,
            self.height - _rows - 1,
            self.height,
            _bg_color,
        );
    }
}

unsafe impl Sync for Framebuffer {}
unsafe impl Send for Framebuffer {}
