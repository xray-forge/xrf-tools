# xrf-image

Pictures as RGBA pixels: their types, reading and writing of image files, and scaling to a size.

It is the only user of the `image` and `png` crates. Every other crate takes the pixel types (`RgbaImage`, `Rgba`,
`GrayImage` and the traits over them) and `imageops` from here. DDS textures are
[xrf-dds](../xrf-dds/README.md)'s, and texture recipes [xrf-texture](../xrf-texture/README.md)'s.

## Choose an operation

| Operation                    | Does                                                                        |
| ---------------------------- | --------------------------------------------------------------------------- |
| `PngFile::encode`            | Encodes a picture as an RGBA PNG with the default settings                  |
| `PngEncoder`                 | Encodes pixels with a compression level, the sRGB tag or a text chunk       |
| `PngFile::write_to_path`     | Writes the PNG, staged so that a failed write leaves the replaced file      |
| `PngFile::decode`            | Decodes a PNG to RGBA                                                       |
| `PngFile::decode_unlimited`  | Does so without the decoder's memory limit, for a picture of our own making |
| `PngFile::read_text`         | Reads a text chunk by its keyword                                           |
| `TgaFile::encode`            | Encodes a picture as an uncompressed 32-bit TGA                             |
| `ImageFileReader::read_rgba` | Reads a BMP, DDS, JPEG, PNG or TGA file, chosen by extension                |
| `ImageFileReader::read_size` | Reads the size of such a file from its header                               |
| `ImageShape::of_bytes`       | Reads a picture's size and format from its header, whatever its name says   |
| `ImageFit::fit_to_bounds`    | Scales a picture into a rectangle, letterboxed                              |

This crate enables no other codec.

`ImageAlpha` tells `ImageFit` how alpha affects averaging: `Coverage` for an icon, where transparent pixels lend no
colour, or `Data` for a bump map, where each channel averages on its own.

## Encode a PNG

```rust
use xrf_image::{PngCompression, PngEncoder, PngFile, Rgba, RgbaImage};

fn main() -> xrf_error::XrfResult {
  let picture = RgbaImage::from_pixel(4, 2, Rgba([255, 0, 0, 255]));
  let plain = PngFile::encode(&picture)?;

  assert_eq!(PngFile::decode(&plain.bytes)?, picture);

  let tagged = PngEncoder::new()
    .with_compression(PngCompression::Balanced)
    .with_srgb()
    .with_text("comment", "a red picture")
    .encode(picture.as_raw(), 4, 2)?;

  assert_eq!(PngFile::read_text(&tagged.bytes, "comment").as_deref(), Some("a red picture"));

  Ok(())
}
```

## Errors

Reading, decoding and encoding return `XrfResult` with the codec's own words. Only `ImageFileReader::read_rgba` names
the file, so any other caller does. Encoding refuses pixels that do not fill the size they are given.

## Checks

Run `cargo test --locked -p xrf-image` from the repository root.
