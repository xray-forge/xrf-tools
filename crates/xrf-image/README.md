# xrf-image

Pictures as RGBA pixels: their types, reading and writing of image files, and scaling to a size.

It is the only user of the `image` and `png` crates. Every other crate takes the pixel types (`RgbaImage`, `Rgba`,
`GrayImage` and the traits over them) and `imageops` from here. For DDS textures, use
[xrf-dds](../xrf-dds/README.md), and for texture recipes, [xrf-texture](../xrf-texture/README.md).

## Choose an operation

| Operation                             | Does                                                                   |
| ------------------------------------- | ---------------------------------------------------------------------- |
| `PngFile::encode`                     | Encodes a picture as an RGBA PNG with the default settings             |
| `PngEncoder`                          | Encodes pixels with a compression level, the sRGB tag or a text chunk  |
| `PngFile::write_to_path`              | Writes the PNG, staged so that a failed write leaves the replaced file |
| `PngFile::decode`                     | Decodes a PNG to RGBA                                                  |
| `PngFile::decode_unlimited`           | Decodes without the 512 MB limit; only for a PNG the application wrote |
| `PngFile::read_text`                  | Reads a text chunk by its keyword                                      |
| `TgaFile::encode`                     | Encodes a picture as an uncompressed 32-bit TGA                        |
| `ImageFileReader::read_rgba`          | Reads a picture file to RGBA                                           |
| `ImageFileReader::read_size`          | Reads the width and height of a picture file from its header           |
| `ImageFileReader::decode_png_or_jpeg` | Decodes a PNG or a JPEG in memory up to a size, by its bytes           |
| `ImageShape::of_bytes`                | Reads the size and format of a picture in memory from its header       |
| `ImageFit::fit_to_bounds`             | Scales a picture into a rectangle, letterboxed                         |

`ImageFileReader` picks the format of a file by its extension: BMP, DDS, JPEG, PNG or TGA. No other codec is built.

`ImageFit` averages pixels when it scales, and `ImageAlpha` sets how. Use `Coverage` for an icon, so transparent
pixels add no colour, and `Data` for a bump map, whose channels are averaged separately.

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

Errors from reading, decoding and encoding carry the codec's message. Only `ImageFileReader::read_rgba` names the file,
so add its path to the errors of other calls. Encoding also refuses pixels that do not fill the given size.

## Checks

Run `cargo test --locked -p xrf-image` from the repository root.
