# xrf-texture

Builds textures and bump pairs from pictures and plain settings, and measures textures.

It builds on [xrf-dds](../xrf-dds/README.md) for DDS files and [xrf-image](../xrf-image/README.md) for other pictures.
The CLI's `dds` commands, the editor's texture editor and [xrf-sprite](../xrf-sprite/README.md) use it. To build
from an X-Ray `.thm` descriptor, use [xray-texture-build](../xray-texture-build/README.md).

## Choose an operation

| Operation                                        | Does                                                             |
| ------------------------------------------------ | ---------------------------------------------------------------- |
| `BuildTextureProcessor::build_into`              | Builds a texture or a bump pair from a source image and settings |
| `GenerateBumpProcessor::generate`                | Produces a bump pair from a height map and gloss                 |
| `CropTextureProcessor::crop`                     | Extracts a DDS region, optionally fits it, writes PNG or DDS     |
| `TextureAlbedo::read`, `AlbedoVerdict`           | Measures a diffuse texture's albedo and judges it                |
| `BumpAlignment::compare`, `BumpAlignmentVerdict` | Measures whether a bump belongs to its diffuse, and judges it    |

The shared parts:

- `ImageFileWriter` writes an image as a DDS file. Its `compare_replaced_dds` checks the file about to be replaced, and
  reports one that cannot be read, or whose size or number of mip levels differs from the new image's.
- `TextureEncodingFormat` and `TextureEncodingQuality` are the five formats and three effort levels the editor offers;
  `to_candidate` and `to_quality` turn them into encoder inputs.

## Build a texture

A `BuildTextureRecipe` holds plain settings, for one texture or for a bump pair:

```rust,no_run
use xrf_dds::{DdsMipFilter, ImageFormat, Quality};
use xrf_image::{Rgba, RgbaImage};
use xrf_texture::{
  BuildTextureFade, BuildTextureLayout, BuildTextureMipmaps, BuildTextureOptions, BuildTextureProcessor,
  BuildTextureRecipe, BuildTextureSettings, TextureDiskWriter,
};

fn main() -> xrf_error::XrfResult {
  let mut writer = TextureDiskWriter::default();
  let built = BuildTextureProcessor::build_into(
    BuildTextureOptions {
      destination: "output/example.dds".into(),
      source: RgbaImage::from_pixel(64, 64, Rgba([128, 128, 255, 255])),
      recipe: BuildTextureRecipe::Texture(BuildTextureSettings {
        layout: BuildTextureLayout::Planar,
        format: ImageFormat::BC3RgbaUnorm,
        is_cut_out: false,
        mipmaps: BuildTextureMipmaps::Filtered {
          filter: DdsMipFilter::Kaiser,
          fade: BuildTextureFade::NONE,
        },
      }),
      normal_map: None,
      quality: Quality::Normal,
    },
    &mut writer,
  )?;

  writer.publish()?;

  println!("{} levels written to {}", built.mipmap_levels, built.destination.display());

  Ok(())
}
```

- `BuildTextureLayout::CubeStrip` makes a cube from six square faces side by side, `+x -x +y -y +z -z`.
- `is_cut_out` makes BC1 cut out the texels below half alpha; without it every block is opaque.
- `BuildTextureRecipe::BumpPair` writes `<name>.dds` and `<name>#.dds` from one source with the height in its colour and
  the gloss in its alpha. `BuildTextureResult::bump` holds the companion's path and the gloss verdict.
- `BuildTextureOptions::normal_map` replaces a pair's derived normals. A single texture refuses one.

### Mip chains and fades

**The `Advanced` chain** ports `Build32MipLevel`. Each level is the 2×2 average of the one above, fades towards
`fade_color` by `fade_amount` percent from level `fade_delay` on, and has its alpha raised by an eighth. The chain stops
when the shorter side reaches one texel. Like the SDK, it pulls blue towards the fade colour's red and red towards its
blue, and refuses a level with an odd side.

**The fade over any other filter** is done by the closed nvDXT library in the SDK. `BuildTextureFade::fade_chain`
infers it: each level from `fade_delay` on moves `fade_amount` percent of the way towards `fade_color` from the faded
level above, rounded, in its own channels, with alpha not raised. It matches the vanilla textures that fade this way
within DXT noise.

## Bump pairs

`GenerateBumpProcessor` ports the SDK's `DXTCompressBump`. For a bump named `<bump>` it writes `<bump>.dds` with the
normals and gloss, and `<bump>#.dds` with the height and what the first file lost to compression. Both are encoded
before either is written, so a cancelled run writes neither. `pair_paths` names both files, and `bump_of` names the
`<texture>_bump` a texture binds. A bump pair is not a standalone normal-map image.

Like the SDK:

- Normals read the colour average truncated to a byte.
- The stored height reads the red channel, rescaled and floored with `EPS_S`.
- Gloss is the height's own alpha (`GenerateBumpGloss::HeightAlpha`), or a constant or separate mask for a source
  without one.
- `GenerateBumpResult::is_gloss_too_dark` reports a mean gloss below 0.1; the pair is written anyway.

Unlike the SDK:

- The mip filter is an option (box by default in the CLI and the editor), and so is the format: DXT5, as the SDK always
  writes, or BC7, which the DX9 renderer cannot load.
- A rescaled height or an error past 255 is clamped, where the SDK keeps its low eight bits.

## Albedo

`TextureAlbedo::read` decodes the largest level within 512 texels a side, each channel through
`xrf_math::srgb_decoded`, as the renderer decodes colour textures. It measures the texels a surface draws: all of them,
or those a cut-out's alpha test keeps. `None` means the test keeps nothing.

It reports the mean colour, the luminance's 5th, 50th and 95th percentiles, and the share of texels under 0.03 and over
0.9 (`AlbedoVerdict::FLOOR` and `CEILING`: charcoal and fresh snow). The coarse spread is the stops between the brighter
and darker tenth of an 8×8 grid of cells; painted large-scale light and shade widen it, as does an atlas of unlike
materials. `AlbedoVerdict` judges the median, so a few highlights or a black border do not decide it.

## Bump alignment

`BumpAlignment::compare` measures whether a bump belongs to its diffuse. `BumpAlignmentLevel::read` decodes each at its
largest level within 512 texels a side, so a survey can release a file before comparing.

- Both levels are sampled over the same texture coordinates, at the coarser of the two along each side.
- The diffuse's colour gradient is correlated with the gradient of the bump's normal, ignoring gloss. Slopes would
  misread aligned atlases, whose bump lies flat along the outlines where the diffuse changes most.
- Chance is the highest correlation of eight shifts of the bump along the tile, placed by Roberts' R2 sequence. The
  verdict judges the lift over it:

| Verdict       | Lift                                  |
| ------------- | ------------------------------------- |
| `Aligned`     | 0.1 or more                           |
| `Doubtful`    | Between 0.03 and 0.1                  |
| `Mismatched`  | Under 0.03                            |
| `Featureless` | Either texture has nothing to compare |

## Cropping

- Cropping reads mip level zero from a DDS, and refuses a region outside it before writing anything.
- `CropTextureOptions` fits the region only when both fit dimensions are given.
- An output ending in `.png` (any case) is written as PNG; anything else as DDS, with the given compression and mipmaps.

## Errors

These are errors: a source that does not fit the recipe's layout or mips, a normal map given for a single texture or
in another size, invalid crop bounds, and read or write failures. Check results too: a cancelled outcome describes a
run that returned `Ok`.

The optional `typescript-bindings` feature derives frontend type metadata.

## Checks

Run `cargo test --locked -p xrf-texture` from the repository root.
