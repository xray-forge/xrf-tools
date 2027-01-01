# xrf-material

Holds the materials that the renderer draws, and X-Ray's descriptions of surfaces and textures, and finds a texture as
the X-Ray renderer does.

The renderer, the editor and the game share these types. The crate reads no material file itself:
[xrf-material-xray-import](../xrf-material-xray-import/README.md) fills the types from X-Ray's.

| Type                     | Says                                                                               |
| ------------------------ | ---------------------------------------------------------------------------------- |
| `Material`               | What the renderer draws for a surface, free of any format                          |
| `XraySurfaceDescriptor`  | How one surface is drawn: its shader, draw mode, textures and lighting model       |
| `XrayMaterialDescriptor` | What one texture's descriptor declares, and the bump pair and detail bound from it |
| `XrayTextureScope`       | Where a texture is looked for: the shared tree, or a level's directory first       |
| `XrayBumpFallback`       | What the engine binds in place of a missing bump texture                           |
| `XrayBumpNaming`         | How a bump and its companion are named                                             |

## Find a texture

```rust,no_run
use xrf_material::XrayTextureScope;
use xrf_vfs::{XrayLogicalPath, XrayMountMode, XraySearchPlan};

fn main() -> xrf_error::XrfResult {
  let search = XraySearchPlan::new()
    .with_root_mode("gamedata", "gamedata", XrayMountMode::Directory)?
    .open()?;
  let scope = XrayTextureScope::of_level(XrayLogicalPath::new("levels\\zaton")?);

  println!("Found: {:?}", scope.locate_texture(&search, "wpn\\wpn_ak74"));

  Ok(())
}
```

`XrayTextureScope` sets where the renderer looks: `shared()` outside a level, `of_level(directory)` inside one, where a
file of the level comes before the shared one.

- `resolve_texture` returns the resolution; `locate_texture` returns the logical path found, or `None` for a missing
  texture or an invalid reference.
- `find_beside_level` looks in the level alone, for a file of any type.

## Materials

`Material` is one of:

| Variant     | Draws                                                                                       |
| ----------- | ------------------------------------------------------------------------------------------- |
| `Standard`  | Any plain surface: its blend, textures, normal map, parallax, reflection, emission and fade |
| `Terrain`   | A ground of four layers that a mask mixes                                                   |
| `Water`     | Water, shaded by the `Fresnel` term or by the layers it names (`WaterShading`)              |
| `Invisible` | Nothing; it keeps its place in a list                                                       |

Build one in code from its default:

```rust
use xrf_material::{Material, MaterialBlend, StandardMaterial};

fn main() {
  let fence = Material::from(StandardMaterial {
    blend: MaterialBlend::Masked { cutoff: 0.5 },
    base_color_texture: Some("metal\\fence".to_owned()),
    ..StandardMaterial::default()
  });

  assert_eq!(fence.get_base_color_texture(), Some("metal\\fence"));
}
```

Textures are names, which the application resolves when the renderer asks for them.

## Texture descriptors

`XrayMaterialDescriptor` carries the located descriptor, its declaration, the bump outcome, the bound bump pair and
detail texture if any, and `material`, the lighting model (`1.0` when no descriptor is read or its weight is no
number).

`XrayMaterialDeclaration` tells apart the ways a texture ends up flat:

- no descriptor, or an unreadable one;
- a texture type `LoadTHM` skips entirely;
- no bump chunk, a disabled mode, or an empty name.

Only `Declared` binds a pair. A missing descriptor does not mean the diffuse texture is missing.

`XrayBumpOutcome` is the worse of the pair's two inputs:

| Outcome   | Meaning                                                                           |
| --------- | --------------------------------------------------------------------------------- |
| `Flat`    | No bump                                                                           |
| `Bumped`  | Both inputs found                                                                 |
| `Dummy`   | A `_bump` file is absent, so the bump shader runs against the engine's flat dummy |
| `Missing` | An input fell back to `ed\ed_not_existing_texture`, or to nothing                 |

Check both the declaration (what was asked for) and the outcome (what was found or substituted).

## Surface descriptors

`XraySurfaceDescriptor` keeps the declaration, the shader a surface's name led to, separate from `XraySurfaceDraw`:
`Opaque`, `AlphaTested`, `Blended`, `Added`, `Multiplied`, `Invisible` or `Water`. A surface whose shader could not be
resolved is `Opaque`; its declaration tells it from an opaque shader.

It also carries the detail texture, terrain layers, bump pair, environment cube, a script's samplers, and the clamp,
distortion, emission, fade, shadow and object-LOD flags. `list_textures` returns every texture it is drawn with.

## Features

`typescript-bindings` derives frontend type metadata.

## Checks

Run `cargo test --locked -p xrf-material` from the repository root.
