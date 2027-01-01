# xray-texture-build

Builds a texture from a source picture as its X-Ray `.thm` descriptor says, as the SDK's `DXTCompress` does, and
describes a finished DDS that has no descriptor.

[xray-thm](../xray-thm/README.md) reads and writes the descriptors, and [xrf-texture](../xrf-texture/README.md) builds
from plain settings; this crate turns the first into the second. The editor's texture editor builds through it, and the
CLI's `xray-thm write` starts new descriptors with it.

## Build a texture

`BuildThmTextureProcessor` reads a descriptor into the recipe of a plain build and builds it:

```rust,no_run
use xrf_dds::Quality;
use xrf_image::{Rgba, RgbaImage};
use xrf_texture::TextureDiskWriter;
use xray_texture_build::{BuildThmTextureOptions, BuildThmTextureProcessor, BuildThmTextureRecipe};
use xray_thm::{ThmFile, ThmFormat};

fn main() -> xrf_error::XrfResult {
  // A descriptor as the SDK starts one, asking for DXT5 with a mip chain; a real one is read with `ThmFile`.
  let mut descriptor = ThmFile::new_texture();

  if let Some(parameters) = descriptor.texture_param.as_mut() {
    parameters.format = ThmFormat::Dxt5;
  }

  let described = BuildThmTextureRecipe::of(&descriptor)?;

  println!("{:?}, omitting {:?}", described.recipe, described.omissions);

  let mut writer = TextureDiskWriter::default();
  let built = BuildThmTextureProcessor::build_into(
    BuildThmTextureOptions {
      destination: "output/example.dds".into(),
      source: RgbaImage::from_pixel(64, 64, Rgba([128, 128, 255, 255])),
      descriptor,
      normal_map: None,
      quality: Quality::Normal,
    },
    &mut writer,
  )?;

  writer.publish()?;

  println!("{} levels written to {}", built.texture.mipmap_levels, built.texture.destination.display());

  Ok(())
}
```

The descriptor decides everything, and nothing is taken from the file being replaced. DXT1, DXT3, DXT5 and RGBA map to
BC1, BC2, BC3 and uncompressed RGBA, and DXT1 Alpha to BC1 with a cut-out. Any other format is refused, and so is a
descriptor without texture parameters, unless it is a bump's.

| Descriptor                    | Built as                                                                       |
| ----------------------------- | ------------------------------------------------------------------------------ |
| Image, normal map, terrain    | One texture (`BuildTextureLayout::Planar`)                                     |
| Cube map                      | A cube from a strip of six faces (`BuildTextureLayout::CubeStrip`)             |
| Bump map                      | A bump pair, as `DXTCompressBump` builds (`BuildTextureRecipe::BumpPair`)      |
| `Advanced` mip filter         | The SDK's own chain (`BuildTextureAdvancedChain`), fade included               |
| Any other filter, mip maps on | A chain the filter reduces from the base, faded as nvDXT fades it (`Filtered`) |

**Bump descriptors** always make a DXT5 pair with a box chain, since `DXTCompressBump` reads neither the descriptor's
format nor its mip settings. A descriptor that names an external normal map needs `BuildThmTextureOptions::normal_map`,
which only the caller can find. Like the SDK, the build refuses a map that is not a 32-bit RGBA normal map of the
source's size, and refuses one the descriptor does not name.

**Omissions** list the settings the descriptor has and the builder does not apply: the colour border, the alpha border
and binary alpha. The SDK passes them to nvDXT, and no shipped texture shows their effect. Dithering is not an omission,
because nvDXT dithers only conversions to 16 bits and documents even that as disabled.

## Describe a finished texture

`TextureEncodedDescriptor::of` creates the descriptor the SDK gives a texture that has none
(`CImageManager::CreateTextureThumbnail`), from the DDS header's size and format:

- The format is read from the file, where the SDK guesses it from the alpha. The caller can name one instead, and must
  for a format no descriptor names, such as BC7.
- BC1 becomes DXT1, never DXT1 Alpha: the header does not say whether its one bit of alpha is used.
- A cube map gets the size of the strip of six faces it is built from. A volume texture is refused.

`format_of` names the descriptor format of a DDS format, and `format_of_encoding` that of a format the editor offers.

## Errors

These are errors: a texture type or format the build cannot write, missing texture parameters, a normal map the
descriptor and the caller disagree on, and whatever the plain build refuses. Check the omissions too: they describe
builds that returned `Ok`.

## Checks

Run `cargo test --locked -p xray-texture-build` from the repository root.
