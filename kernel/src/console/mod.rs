use spin::Mutex;

use crate::{
    console::font::{GLYPH_HEIGHT, GLYPH_WIDTH, get_glyph},
    drivers::framebuffer::Framebuffer,
};

pub mod font;

pub static CONSOLE: Mutex<Option<Console>> = Mutex::new(None);

pub fn init(_console: Console) {
    *CONSOLE.lock() = Some(_console);
}

pub struct Console {
    fb: Framebuffer,
    cursor_x: usize,
    cursor_y: usize,
    fg_color: u32,
    bg_color: u32,
}

impl Console {
    pub fn new(
        _fb: Framebuffer,
        _cursor_x: usize,
        _cursor_y: usize,
        _fg_color: u32,
        _bg_color: u32,
    ) -> Self {
        Self {
            fb: _fb,
            cursor_x: _cursor_x,
            cursor_y: _cursor_y,
            fg_color: _fg_color,
            bg_color: _bg_color,
        }
    }

    fn new_line(&mut self) {
        self.cursor_x = 0;

        if self.cursor_y > (self.fb.get_height() - GLYPH_HEIGHT * 2) {
            self.fb.scroll_up(GLYPH_HEIGHT, self.bg_color);
        } else {
            self.cursor_y += GLYPH_HEIGHT;
        }
    }

    pub fn write_char(&mut self, _c: char) {
        if _c == '\n' {
            self.new_line();
        } else {
            let char_array: [u8; 8] = get_glyph(_c);

            if (self.cursor_x + GLYPH_WIDTH) > self.fb.get_width() {
                self.new_line();
            }

            for (row_index, row) in char_array.iter().enumerate() {
                for col in 0..8 {
                    if row >> col & 1 == 0 {
                        self.fb.put_pixel(
                            self.cursor_x + col,
                            self.cursor_y + row_index,
                            self.bg_color,
                        );
                    } else {
                        self.fb.put_pixel(
                            self.cursor_x + col,
                            self.cursor_y + row_index,
                            self.fg_color,
                        )
                    }
                }
            }
            self.cursor_x += GLYPH_WIDTH;
        }
    }
}

impl core::fmt::Write for Console {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        for c in s.chars() {
            self.write_char(c);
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
    use core::fmt::Write;
    without_interrupts(|| {
        if let Some(console) = CONSOLE.lock().as_mut() {
            console.write_fmt(args).unwrap();
        }
    })
}
