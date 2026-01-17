use embedded_graphics::{
    geometry::Size,
    image::ImageRaw,
    mono_font::{DecorationDimensions, MonoFont},
    pixelcolor::BinaryColor,
};

use crate::fonts::INTER_GLYPH_MAPPING;

pub static INTER_24: MonoFont = MonoFont {
    image: ImageRaw::<BinaryColor>::new(include_bytes!("raw/inter_24.raw"), 448),
    glyph_mapping: &INTER_GLYPH_MAPPING,
    character_size: Size::new(28, 24),
    character_spacing: 0,
    baseline: 17,
    underline: DecorationDimensions::new(17 + 2, 1),
    strikethrough: DecorationDimensions::new(24 / 2, 1),
};
