# xray-shaders

Reads X-Ray shaders in the three forms the game ships:

| Form               | Type                             | Holds                                                                   |
| ------------------ | -------------------------------- | ----------------------------------------------------------------------- |
| `shaders.xr`       | `ShaderLibraryFile`              | The compiled blender library                                            |
| `shaders_xrlc.xr`  | `ShaderCompilerFile`             | The level compiler's per-shader settings                                |
| `shaders\` sources | `XrayShaderScript`, `XrayShader` | `.s` Lua scripts, and the HLSL or GLSL sources they name, with includes |

[xrf-material-xray-import](../xrf-material-xray-import/README.md) resolves how a surface looks from the library and the
scripts, and `xray-gamedata` verifies all three forms.

## The blender library

A shader name used by a mesh, level surface or config, such as `models\model_aref`, resolves to one compiled blender.
`ShaderLibraryFile` reads the library from a path, an open file, bytes or a chunk reader. `find_blender` finds a blender
by its exact name, and `blenders` iterates in no particular order.

The engine opens blender chunks by ID, from 0 up, until one is missing. Reading does the same, and refuses:

- a chunk the engine never reaches, after a gap or with a repeated ID;
- a library without its blenders chunk (ID 2);
- a name defined twice;
- a blender chunk not read whole;
- a property type the engine never writes (11 and above, `XrfError::Unsupported`), whose size is unknown.

A `ShaderBlender` holds its class, name, the machine and time it was saved at, the class's format version, and its
properties in file order.

- `ShaderBlenderClass` is the engine's eight-character tag. Constants name the known ones (`MODEL`, `DEFAULT_AREF`,
  `TREE`, …), and `tag()` returns one without its padding.
- A property is a name and a `ShaderBlenderPropertyValue`. `integer`, `boolean` and `token` read one by name, and return
  `None` when it is missing or of another type.
- Marker properties start groups: `group(marker)` returns one group's properties, and `texture(marker, name)` a texture
  in it.
- `base_texture(textures)` resolves the base slot for a surface with that texture list: `$base0` to `$base7` index the
  list, and any other name is the texture itself.

A blender writes back byte for byte through `xray_chunk::ChunkReadWrite`. The library has no writer. Text fields are
null-terminated Windows-1251 of a fixed size, and a value too long for its field is refused on write.

## The compiler table

`ShaderCompilerFile` reads and writes `shaders_xrlc.xr`, a plain array of 144-byte `ShaderCompilerShader` records: a
128-byte name, flags, vertex translucency, vertex ambient, and lightmap density in texels per unit.

- A size that is not a whole number of records is refused, as the engine asserts.
- Bytes after a name's terminator are kept in `name_trailing`, so `write` reproduces the file byte for byte. A name
  changed without them is refused.
- `find_shader` ignores ASCII case, as the compiler does.
- Both types serialize with serde, in camelCase.

## Shader scripts

A `.s` script is Lua the renderer runs to build a shader's passes. `XrayShaderScript::parse` reads one without running
it:

```rust
use xray_shaders::{XrayShaderPass, XrayShaderScript};

fn main() -> xrf_error::XrfResult {
  let script = XrayShaderScript::parse(
    "shaders/r3/example.s",
    "function normal(shader) shader:begin(\"vertex\", \"pixel\") : zb(true, false) end",
  )?;
  let pass = script.pass_of(XrayShaderPass::BASE_FUNCTION).expect("a base pass");

  assert_eq!(pass.vertex_shader(), "vertex");
  assert_eq!(pass.pixel_shader(), "pixel");
  assert!(pass.state().is_depth_tested && !pass.state().is_depth_written);

  Ok(())
}
```

A pass is a `shader:begin` call with two literal names, or three where DX10 and later add a geometry program between
them. Computed names are not evaluated, and calls in comments are ignored. `pass_of(function)` returns a function's
first pass; the function decides when the engine compiles it:

| Constant                 | Function    | Element                                                       |
| ------------------------ | ----------- | ------------------------------------------------------------- |
| `BASE_FUNCTION`          | `normal`    | A surface's base element                                      |
| `DETAILED_BASE_FUNCTION` | `normal_hq` | Replaces `normal` where the base texture has a detail texture |
| `SPECIAL_FUNCTION`       | `l_special` | The distortion or emissive element                            |
| `SHADOW_FUNCTION`        | `l_point`   | The deferred renderers' shadow element                        |

`state()` is the render state chained onto `begin` (`blend`, `aref`, `zb`, `wmark`, `distort`, `emissive`). A pass with
nothing chained tests and writes depth and does not blend.

`samplers()` are the textures bound before the function's next `begin`, in source order, by `shader:sampler` or DX10's
`shader:dx10texture`. An `XrayShaderSamplerTexture` is a literal name, a parameter the renderer passes, a global, or
unresolved. `file()` returns a name only for a real file, not for an engine target such as `$user$sky0`.

## Shader sources and includes

`XrayShader::load` reads a source and, recursively, every file it includes, for one `ShaderRenderer`. The caller
provides the storage as an `XrayShaderSourceLoader`, which returns `Ok(None)` for a missing path and `Err` for a file it
cannot read.

Include paths resolve below the shaders root, never relative to the including file:

| Renderer    | Include syntax                                          | Search order below the shaders root |
| ----------- | ------------------------------------------------------- | ----------------------------------- |
| `DirectX11` | A line starting `#include "path"` or `#include <path>`  | `r3/`, then the shaders root        |
| `OpenGl`    | Every `#include "path"` in a line, even one behind `//` | `gl/`                               |

```rust
use std::path::{Path, PathBuf};

use xrf_collections::HashMap;
use xrf_error::XrfResult;
use xray_shaders::{ShaderRenderer, XrayShader, XrayShaderSourceLoader};

struct MemoryLoader(HashMap<PathBuf, Vec<u8>>);

impl XrayShaderSourceLoader for MemoryLoader {
  fn load_source(&self, path: &Path) -> XrfResult<Option<Vec<u8>>> {
    Ok(self.0.get(path).cloned())
  }
}

fn main() -> XrfResult {
  let root: &Path = Path::new("shaders");
  let loader = MemoryLoader(HashMap::from([
    (root.join("r3/main.ps"), b"#include \"shared/common.h\"\n".to_vec()),
    (root.join("shared/common.h"), b"float value;\n".to_vec()),
  ]));
  let shader: XrayShader = XrayShader::load(root.join("r3/main.ps"), ShaderRenderer::DirectX11, root, &loader)?;

  // `r3/shared/common.h` is absent, so DirectX 11 falls back to the shaders root.
  assert_eq!(shader.imports()[0].path(), "shared/common.h");
  assert_eq!(shader.imports()[0].shader().path(), root.join("shared/common.h"));

  Ok(())
}
```

A failure is an `XrayShaderLoadError` that says whether a file is missing, an include is malformed, includes form a
cycle, or the loader failed. It converts into `XrfError` with `?`.

`XrayShader::is_source_path` recognizes a source by its extension (`h`, `vs`, `ps`, `cs`, `hs`, `ds`, `gs`), ignoring
ASCII case. `.s` scripts are not sources.

## Limitations

- Nothing compiles a shader here. `XrayShaderCompiler` is the interface for a caller's backend, and
  `XrayShaderPlaceholderCompiler` always fails with `XrfError::Unsupported`.
- `ShaderRenderer` covers DirectX 11 (`r3`) and OpenGL (`gl`), not the legacy `r1` and `r2` paths.

## Checks

Run `cargo test --locked -p xray-shaders`. For dependants' tests, the `fixtures` feature exports `ShaderBlenderFixture`,
which builds blenders like the shipped classes, and `ShaderLibraryFixture`, which writes a `shaders.xr` of them.
