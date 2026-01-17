#!/usr/bin/env python3
import argparse
import io
import math
import os
import zipfile

from PIL import Image, ImageDraw, ImageFont

GLYPHS = " 0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz:.-_%+/()[],"
GLYPHS_PER_ROW = 16
PAD_X = 1


def load_ttf(zip_path: str, ttf_name: str) -> bytes:
    with zipfile.ZipFile(zip_path) as zf:
        return zf.read(ttf_name)


def max_bbox_height(font: ImageFont.FreeTypeFont) -> int:
    img = Image.new("1", (200, 200), 0)
    draw = ImageDraw.Draw(img)
    max_h = 0
    for ch in GLYPHS:
        bbox = draw.textbbox((0, 0), ch, font=font, anchor="ls")
        max_h = max(max_h, bbox[3] - bbox[1])
    return max_h


def select_size(ttf_data: bytes, target_height: int) -> ImageFont.FreeTypeFont:
    best = None
    for size in range(8, 128):
        font = ImageFont.truetype(io.BytesIO(ttf_data), size)
        h = max_bbox_height(font)
        if h == target_height:
            return font
        if h < target_height:
            best = font
        if h > target_height and best is not None:
            return best
    raise RuntimeError("Failed to find suitable font size.")


def compute_metrics(font: ImageFont.FreeTypeFont):
    img = Image.new("1", (200, 200), 0)
    draw = ImageDraw.Draw(img)
    min_left = 0
    max_right = 0
    for ch in GLYPHS:
        bbox = draw.textbbox((0, 0), ch, font=font, anchor="ls")
        min_left = min(min_left, bbox[0])
        max_right = max(max_right, bbox[2])
    cell_width = (max_right - min_left) + (PAD_X * 2)
    x_offset = -min_left + PAD_X
    return cell_width, x_offset


def render_font(ttf_data: bytes, target_height: int, out_prefix: str, out_dir: str):
    font = select_size(ttf_data, target_height)
    ascent, descent = font.getmetrics()
    baseline = target_height - descent

    cell_width, x_offset = compute_metrics(font)
    rows = math.ceil(len(GLYPHS) / GLYPHS_PER_ROW)
    img_w = GLYPHS_PER_ROW * cell_width
    img_h = rows * target_height

    img = Image.new("1", (img_w, img_h), 0)
    draw = ImageDraw.Draw(img)

    for idx, ch in enumerate(GLYPHS):
        row = idx // GLYPHS_PER_ROW
        col = idx % GLYPHS_PER_ROW
        x = col * cell_width + x_offset
        y = row * target_height + baseline
        draw.text((x, y), ch, font=font, fill=1, anchor="ls")

    raw_path = os.path.join(out_dir, "raw", f"{out_prefix}_{target_height}.raw")
    os.makedirs(os.path.dirname(raw_path), exist_ok=True)
    data = bytearray()
    pixels = img.load()
    for y in range(img_h):
        byte = 0
        bits = 0
        for x in range(img_w):
            bit = 1 if pixels[x, y] else 0
            byte = (byte << 1) | bit
            bits += 1
            if bits == 8:
                data.append(byte)
                byte = 0
                bits = 0
        if bits:
            data.append(byte << (8 - bits))

    with open(raw_path, "wb") as f:
        f.write(data)

    rs_path = os.path.join(out_dir, f"inter_{target_height}.rs")
    with open(rs_path, "w", encoding="ascii") as f:
        f.write(
            "use embedded_graphics::{\n"
            "    geometry::Size,\n"
            "    image::ImageRaw,\n"
            "    mono_font::{DecorationDimensions, MonoFont},\n"
            "    pixelcolor::BinaryColor,\n"
            "};\n"
            "\n"
            "use crate::fonts::INTER_GLYPH_MAPPING;\n"
            "\n"
            f"pub static INTER_{target_height}: MonoFont = MonoFont {{\n"
            f"    image: ImageRaw::<BinaryColor>::new(include_bytes!(\"raw/{out_prefix}_{target_height}.raw\"), {img_w}),\n"
            f"    glyph_mapping: &INTER_GLYPH_MAPPING,\n"
            f"    character_size: Size::new({cell_width}, {target_height}),\n"
            "    character_spacing: 0,\n"
            f"    baseline: {baseline},\n"
            f"    underline: DecorationDimensions::new({baseline} + 2, 1),\n"
            f"    strikethrough: DecorationDimensions::new({target_height} / 2, 1),\n"
            "};\n"
        )


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument(
        "--zip",
        default="/home/david/Downloads/Inter-4.0.zip",
        help="Path to Inter zip archive.",
    )
    parser.add_argument(
        "--out-dir", default="src/fonts", help="Output directory for font modules."
    )
    args = parser.parse_args()

    regular = load_ttf(args.zip, "extras/ttf/Inter-Regular.ttf")
    for target in (24, 32, 48):
        render_font(regular, target, "inter", args.out_dir)


if __name__ == "__main__":
    main()
