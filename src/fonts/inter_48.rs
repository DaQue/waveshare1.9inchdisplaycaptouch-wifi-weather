use embedded_graphics::{
    geometry::Size,
    image::ImageRaw,
    mono_font::{DecorationDimensions, MonoFont},
    pixelcolor::BinaryColor,
};

use crate::fonts::INTER_GLYPH_MAPPING;

pub static INTER_48: MonoFont = MonoFont {
    image: ImageRaw::<BinaryColor>::new(include_bytes!("raw/inter_48.raw"), 832),
    glyph_mapping: &INTER_GLYPH_MAPPING,
    character_size: Size::new(52, 48),
    character_spacing: 0,
    baseline: 35,
    underline: DecorationDimensions::new(35 + 2, 1),
    strikethrough: DecorationDimensions::new(48 / 2, 1),
};
