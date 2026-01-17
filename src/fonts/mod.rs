use embedded_graphics::mono_font::mapping::StrGlyphMapping;

const INTER_MAPPING_STR: &str = concat!(
    " ",
    "\0",
    "09",
    "\0",
    "AZ",
    "\0",
    "az",
    ":.-_%+/()[],"
);

pub const INTER_GLYPH_MAPPING: StrGlyphMapping =
    StrGlyphMapping::new(INTER_MAPPING_STR, 0);

pub mod inter_24;
pub mod inter_32;
pub mod inter_48;

pub use inter_24::INTER_24;
pub use inter_32::INTER_32;
pub use inter_48::INTER_48;
