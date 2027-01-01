# xrf-material-xray-import

Finds X-Ray's textures, describes how its engine draws a surface, and reads the description into a material of
[xrf-material](../xrf-material/README.md).

Two independent sources decide how a surface is drawn, and neither is stored in the mesh:

| Source                                     | Decides                                          | Engine                                       |
| ------------------------------------------ | ------------------------------------------------ | -------------------------------------------- |
| The texture's `.thm` descriptor            | Bump pair, detail texture, lighting model        | `CTextureDescrMngr`, `CRender::texture_load` |
| The shader name (a script or `shaders.xr`) | Whether and how alpha is read, and the draw mode | The blender's own `Compile`                  |

A mesh's diffuse texture name does not determine its alpha mode; its shader does.

The level reader, the icon renderer, the editor's level, model and texture views, and the texture verifier use it.
Binary THM parsing is in [xray-thm](../xray-thm/README.md); the shader library and scripts are in
[xray-shaders](../xray-shaders/README.md).

| Type                     | Says                                                                               |
| ------------------------ | ---------------------------------------------------------------------------------- |
| `XrayMaterialImport`     | The renderer's material of a described surface or sprite                           |
| `XraySurfaceDescriptor`  | How one surface is drawn: its shader, draw mode, textures and lighting model       |
| `XrayMaterialDescriptor` | What one texture's descriptor declares, and the bump pair and detail bound from it |
| `XrayTextureScope`       | Where a texture is looked for: the shared tree, or a level's directory first       |
| `XrayBumpFallback`       | What the engine binds in place of a missing bump texture                           |
| `XrayBumpNaming`         | How a bump and its companion are named                                             |

## Describe a material and a surface

```rust,no_run
use xrf_material_xray_import::{XrayMaterialResolver, XraySurfaceResolver, XrayTextureScope};
use xrf_vfs::{XrayMountMode, XraySearchPlan};

fn main() -> xrf_error::XrfResult {
  let search = XraySearchPlan::new()
    .with_root_mode("gamedata", "gamedata", XrayMountMode::Directory)?
    .open()?;
  let material = XrayMaterialResolver::describe_texture(&search, &XrayTextureScope::shared(), "wpn\\wpn_ak74");

  println!("Bump outcome: {:?}", material.outcome);

  let surfaces = XraySurfaceResolver::open(&search, XrayTextureScope::shared());
  let surface = surfaces.describe("models\\model", &["wpn\\wpn_ak74".to_owned()]);

  println!("Declaration: {:?}; draw: {:?}", surface.declaration, surface.draw);

  Ok(())
}
```

The caller mounts the sources and decides which roots the `XraySearch` covers, in what order.

## Read a material

`XrayMaterialImport::read(surface, base)` turns a described surface into the `Material` the renderer draws. Every rule
that depends on the name of an X-Ray class, shader or texture is applied there: glass, steep parallax, reflections and
the water programs. `base` is the texture that colours the surface: its own first one, or the picture of a model that
brings its own.

Sprites, bolts and grass have readers of their own:

| Function                 | Returns                                                    |
| ------------------------ | ---------------------------------------------------------- |
| `read_particle`          | The `ParticleMaterial` of an effect's sprite               |
| `read_thunderbolt_blend` | How a thunderbolt's model or glow is laid over the scene   |
| `read_grass_cutoff`      | The alpha below which a grass model's texels are not drawn |

## Find a texture

`XrayTextureScope` sets where the renderer looks: `shared()` outside a level, `of_level(directory)` inside one, where a
file of the level comes before the shared one.

- `resolve_texture` returns the resolution; `locate_texture` returns the logical path found, or `None` for a missing
  texture or an invalid reference.
- `find_beside_level` looks in the level alone, for a file of any type.

## Choose a resolver

**Textures.** `XrayMaterialResolver`:

- `describe_texture(search, scope, reference)` finds a texture's `.thm` and resolves its bump pair and detail.
- `describe_descriptor` starts from an already located THM, outside any level. The diffuse texture need not exist, so it
  suits checking all THMs of a tree.
- `describe_read_descriptor` starts from an already parsed THM; `read_descriptor` parses one through the search's cache.

**Surfaces.** Open an `XraySurfaceResolver` once with a search and a scope, then call `describe(shader_name, textures)`
per surface, or `describe_submesh` for a model's submesh, which names one texture. It reads the shader library once;
reuse it for every surface, and open a new one when the library changes.

**In a level**, by the `XrayTextureScope` given:

- The level's own `.thm` is read over the shared one, as `LoadTHM("$level$")` does. It replaces the bump and the
  material, and the detail only when it names one that a flag switches on. A level THM whose type `LoadTHM` skips
  changes nothing.
- Bump inputs resolve in the level first. A `_bump` name that the shared tree lacks gets the engine's dummy, even when
  the level has the file.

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

## Alpha and draw mode

Surfaces are described for the vanilla engine's DX11 renderer, its default.

**Scripts first.** `XraySurfaceResolver::describe` looks for a shader script, `shaders\r3\<name>.s` (with `\` in the
name read as `_`), before the library, because the engine uses a script instead of the library entry when one exists.

- Scripts in both the `sampler():texture()` and `dx10texture` dialects are read.
- The `normal_hq` pass is the one compiled when the base texture has a detail.
- A scripted surface reports `XraySurfaceDeclaration::Scripted` and the texture each sampler binds.

**Otherwise the blender class decides**, reporting one of:

- `Described`, with its alpha switch, reference and strict sorting;
- `Undeclared`, `NoLibrary`, `Unreadable`, `Undefined` or `Unmodelled`, when the shader could not be resolved.

A setting the library omits reads as its class's default: `Alpha ref` 32 (200 for the level cut-out classes), and
`Texture clamp` on.

**Draw mode.**

- A model asking for strict sorting, or for alpha below a reference of 16, blends rather than cutting out.
- A surface whose shader could not be resolved is `Opaque`, as DX11 draws it with `stub_default.s`.
- The bump pair and detail bind only in a deferred pass; the forward pass of a blended surface samples only the base.

## Limits

- Missing and unreadable files are reported in the declaration, not as errors.
- `find_textures_ltx` locates a possible `textures\textures.ltx` override but does not interpret it.
- The crate does not decode pixels, compile shaders, or render.

## Features

- `fixtures` exposes builders of descriptors and gamedata trees for tests.
- `typescript-bindings` derives frontend type metadata of the descriptors.

## Checks

Run `cargo test --locked -p xrf-material-xray-import` from the repository root.
