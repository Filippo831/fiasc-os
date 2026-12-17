use font8x8::{BASIC_FONTS, UnicodeFonts};

pub const GLYPH_HEIGHT: usize = 8;
pub const GLYPH_WIDTH: usize = 8;

pub fn get_glyph(_c: char) -> [u8; 8] {
    return BASIC_FONTS
        .get(_c)
        .or_else(|| BASIC_FONTS.get('?'))
        .unwrap_or([0xFF; 8])
}
