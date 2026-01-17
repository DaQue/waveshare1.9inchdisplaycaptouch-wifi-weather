use embedded_graphics::{
    geometry::Size,
    image::ImageRaw,
    mono_font::{DecorationDimensions, MonoFont},
    pixelcolor::BinaryColor,
};

use crate::fonts::INTER_GLYPH_MAPPING;

pub static INTER_32: MonoFont = MonoFont {
    image: ImageRaw::<BinaryColor>::new(include_bytes!("raw/inter_32.raw"), 560),
    glyph_mapping: &INTER_GLYPH_MAPPING,
    character_size: Size::new(35, 32),
    character_spacing: 0,
    baseline: 24,
    underline: DecorationDimensions::new(24 + 2, 1),
    strikethrough: DecorationDimensions::new(32 / 2, 1),
};
