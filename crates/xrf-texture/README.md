# xrf-texture

X-Ray texture recipes and the operations that build them: textures from `.thm` descriptors, bump pairs, and texture
measurements, plus the image reading, fitting and writing they share.

It sits above [xrf-dds](../xrf-dds/README.md), which reads and encodes DDS files, and below the CLI's `dds` commands,
the editor's texture editor and [xrf-sprite](../xrf-sprite/README.md)'s sprite sheets. For THM dependency
resolution, use [xrf-material](../xrf-material/README.md).

## Choose an operation

| Operation                                        | Does                                                                                |
| ------------------------------------------------ | ----------------------------------------------------------------------------------- |
| `BuildTextureProcessor::build`                   | Rebuilds a texture from a source image as its `.thm` says (the SDK's `DXTCompress`) |
| `BuildTextureRecipe::of`                         | Reads a descriptor as a recipe                                                      |
| `GenerateBumpProcessor::generate`                | Produces a bump pair from a height map and gloss                                    |
| `CropTextureProcessor::crop`                     | Extracts a DDS region, optionally fits it, writes PNG or DDS                        |
| `TextureAlbedo::read`, `AlbedoVerdict`           | Measures a diffuse texture's albedo and judges it                                   |
| `BumpAlignment::compare`, `BumpAlignmentVerdict` | Measures whether a bump belongs to its diffuse, and judges it                       |

The shared parts:

- `ImageFileReader::read_rgba` reads authoring input as BMP, DDS, JPEG, PNG or TGA, chosen by extension. No other
  `image` codec is built.
- `ImageFit` scales an image into a rectangle, letterboxed, and `ImageFileWriter` writes DDS or PNG. `ImageAlpha` tells
  how alpha affects averaging: `Coverage` for an icon, where transparent pixels lend no colour, or `Data` for a bump
  map, where each channel averages on its own.
- `TextureEncodingFormat` and `TextureEncodingQuality` are the five formats and three effort levels the editor offers;
  `to_candidate` and `to_quality` turn them into encoder inputs.

## Build from a THM recipe

```rust,no_run
use xrf_dds::{Quality, Rgba, RgbaImage};
use xrf_texture::{BuildTextureOptions, BuildTextureProcessor, BuildTextureRecipe};
use xray_thm::{ThmFile, ThmFormat};

fn main() -> xrf_error::XrfResult {
  // A descriptor as the SDK starts one, asking for DXT5 with a mip chain; a real one is read with `ThmFile`.
  let mut descriptor = ThmFile::new_texture();

  if let Some(parameters) = descriptor.texture_param.as_mut() {
    parameters.format = ThmFormat::Dxt5;
  }

  let recipe = BuildTextureRecipe::of(&descriptor)?;

  println!("{:?} {:?}, {:?}, omitting {:?}", recipe.layout, recipe.format, recipe.mipmaps, recipe.omissions);

  let built = BuildTextureProcessor::build(&BuildTextureOptions {
    destination: "output/example.dds".into(),
    source: RgbaImage::from_pixel(64, 64, Rgba([128, 128, 255, 255])),
    descriptor,
    normal_map: None,
    quality: Quality::Normal,
  })?;

  println!("{} levels written to {}", built.mipmap_levels, built.destination.display());

  Ok(())
}
```

The descriptor decides everything, and nothing is taken from the file being replaced. DXT1, DXT3, DXT5 and RGBA map to
BC1, BC2, BC3 and uncompressed RGBA. DXT1 Alpha maps to BC1 whose one bit of alpha cuts out the texels below half. Any
other format is refused, and so is a descriptor without texture parameters, unless it is a bump's.

| Descriptor                    | Built as                                                                          |
| ----------------------------- | --------------------------------------------------------------------------------- |
| Image, normal map, terrain    | One texture (`BuildTextureLayout::Planar`)                                        |
| Cube map                      | A cube from six square faces side by side, `+x -x +y -y +z -z` (`CubeStrip`)      |
| Bump map                      | The `<name>.dds` and `<name>#.dds` pair, as `DXTCompressBump` builds (`BumpPair`) |
| `Advanced` mip filter         | The SDK's own chain (`BuildTextureAdvancedChain`), fade included                  |
| Any other filter, mip maps on | A chain the filter reduces from the base, faded as nvDXT fades it (`Filtered`)    |

**Bump descriptors** take one source with the height in its colour and the gloss in its alpha. The pair is always DXT5
with a box chain, since `DXTCompressBump` reads neither the descriptor's format nor its mip settings.
`BuildTextureResult::bump` holds the companion's path and the gloss verdict. A descriptor that names an external normal
map needs `BuildTextureOptions::normal_map`, which only the caller can find. Like the SDK, the build refuses a map that
is not a 32-bit RGBA normal map of the source's size, and refuses one the descriptor does not name.

**The `Advanced` chain** ports `Build32MipLevel`. Each level is the 2×2 average of the one above, fades towards
`fade_color` by `fade_amount` percent from level `fade_delay` on, and has its alpha raised by an eighth. The chain stops
when the shorter side reaches one texel. Like the SDK, it pulls blue towards the fade colour's red and red towards its
blue, and refuses a level with an odd side.

**The fade over any other filter** is done by the closed nvDXT library in the SDK. `BuildTextureFade::fade_chain`
infers it: each level from `fade_delay` on moves `fade_amount` percent of the way towards `fade_color` from the faded
level above, rounded, in its own channels, with alpha not raised. It matches the vanilla textures that fade this way
within DXT noise.

**Omissions** list the settings the descriptor has and the builder does not apply: the colour border, the alpha border
and binary alpha. The SDK passes them to nvDXT, and no shipped texture shows their effect. Dithering is not an omission,
because nvDXT dithers only conversions to 16 bits and documents even that as disabled.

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

These are errors: unsupported recipes, missing texture parameters, invalid crop bounds, and read or write failures.
Check results too: omissions and cancelled outcomes describe runs that returned `Ok`.

The optional `typescript-bindings` feature derives frontend type metadata.

## Checks

Run `cargo test --locked -p xrf-texture` from the repository root.
