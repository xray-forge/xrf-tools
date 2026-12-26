# xrf-renderer-derive

The renderer's derive macros:

| Derive               | Declares                              |
| -------------------- | ------------------------------------- |
| `ShaderStruct`       | A struct shared between WGSL and Rust |
| `PassParameters`     | One bind group of a pass              |
| `IncludedParameters` | Bindings that several passes share    |
| `ShaderPermutation`  | A shader's `override` constants       |

Import them from [xrf-renderer-core](../xrf-renderer-core/README.md): their expansions name `::xrf_renderer_core` and do
not compile without it. Each takes a struct with named fields, and reports anything it refuses as a compile error on the
offending tokens.

## `ShaderStruct`

The derive computes WGSL's layout from each member's `ShaderType` and asserts at compile time that Rust's layout matches.

- The struct must be `#[repr(C)]` and `bytemuck::Pod`, and may not be generic.
- Members starting with an underscore are padding: written in Rust, left out of WGSL, which pads implicitly. At least
  one member must not be padding.
- The WGSL name is the struct's own unless `#[shader(name = "...")]` sets it.

```rust
use xrf_math::glam::{Vec3, Vec4};
use xrf_renderer_core::{ShaderStruct, ShaderType};

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
struct Light {
  position: Vec3,
  radius: f32,
  color: Vec4,
}

assert_eq!(Light::SIZE, 32);
assert_eq!(
  Light::get_wgsl_declaration(),
  "struct Light {\n  position: vec3<f32>,\n  radius: f32,\n  color: vec4<f32>,\n}\n"
);
```

Where Rust packs members tighter than WGSL, the padding must be written out. Here WGSL puts `max` at byte sixteen and
Rust at twelve:

```rust,compile_fail
use xrf_math::glam::Vec3;
use xrf_renderer_core::ShaderStruct;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
struct Box3 {
  min: Vec3,
  // Missing: _pad: f32,
  max: Vec3,
}
```

## `PassParameters`

Each field is one binding. The derive produces the bind group's layout, its WGSL declarations, the graph accesses the
pass makes and what each binding binds this frame.

```rust
use xrf_renderer_core::{GraphTexture, PassParameters};

#[derive(PassParameters)]
#[parameters(group = 1)]
struct Shade {
  #[texture(d2, float)]
  source: GraphTexture,
  #[storage_texture(d2, rgba16float, write)]
  destination: GraphTexture,
}

assert_eq!(
  Shade::get_wgsl_bindings(),
  "@group(1) @binding(0) var source: texture_2d<f32>;\n\
   @group(1) @binding(1) var destination: texture_storage_2d<rgba16float, write>;\n"
);
```

`#[parameters(group = G)]` is required, once. Every field has exactly one kind attribute:

| Attribute                   | Field type                              | WGSL declares                       |
| --------------------------- | --------------------------------------- | ----------------------------------- |
| `#[uniform]`                | `UniformBinding<T>`                     | `var<uniform> name: T`              |
| `#[storage]`                | `StorageArray<T>`, `StorageArrayMut<T>` | `var<storage, read> name: array<T>` |
| `#[storage]`                | `StorageValue<T>`, `StorageValueMut<T>` | `var<storage, read> name: T`        |
| `#[texture(..)]`            | `GraphTexture`                          | `texture_2d<f32>` and similar       |
| `#[texture(..)]`            | `[GraphTexture; N]`                     | `binding_array<T, N>`               |
| `#[storage_texture(..)]`    | `GraphTexture`                          | `texture_storage_2d<F, A>` etc.     |
| `#[sampler(..)]`            | `&wgpu::Sampler`                        | `sampler`, `sampler_comparison`     |
| `#[acceleration_structure]` | `AccelerationStructureBinding<'_>`      | `acceleration_structure`            |
| `#[include]`                | An `IncludedParameters` struct          | That struct's bindings              |

Attribute words, of which an unknown one or a second of the same kind is refused:

- `#[texture(dimension, sample)]`: `d2`, `d2_array`, `cube`, `cube_array` or `d3`; and `float`, `unfilterable`, `uint`,
  `sint` or `depth`. A 3D depth texture is refused.
- `#[storage_texture(dimension, format, access)]`: `d2`, `d2_array` or `d3`; `rgba8unorm`, `rgba16float`, `rgba32float`,
  `rg32float`, `r32float`, `r32uint`, `r32sint` or `rgba32uint`; and `read`, `write` or `read_write`.
- `#[sampler(kind)]`: `filtering`, `non_filtering` or `comparison`.

Rules:

- Fields are numbered from 0, each one after the previous, unless `#[binding(N)]` sets the index, so passes sharing a
  module can keep their bindings apart. An index used twice is refused, and so is a uniform numbered below an earlier
  one, because wgpu would swap their dynamic offsets.
- The `Mut` storage forms are `read_write`. A storage array whose elements WGSL spaces further apart than Rust, such as
  `Vec3`, does not compile.
- Every stage sees a binding, except that a vertex shader cannot see a writable one or an acceleration structure.
- Type and const parameters are refused, because the layout is cached by the struct's name. Lifetimes are allowed.
- A field's name is its WGSL name. The derive does not check for WGSL's reserved words (`target`, `filter`, …); a naga
  check in the pass's tests does.

## `IncludedParameters`

Declares bindings that several passes share, taken in as an `#[include]` field of their `PassParameters` or of another
such struct. They are numbered in a run after every index before the field, so neither they nor any field after them can
be numbered by hand. Each WGSL name joins the including field's name and the binding's own, so one struct can be included
twice.

```rust
use xrf_renderer_core::{GraphTexture, IncludedParameters, PassParameters};

#[derive(IncludedParameters)]
struct Cascades {
  #[texture(d2_array, depth)]
  near: GraphTexture,
  #[texture(d2_array, depth)]
  far: GraphTexture,
}

#[derive(PassParameters)]
#[parameters(group = 1)]
struct Lit {
  #[texture(d2, float)]
  albedo: GraphTexture,
  #[include]
  sun: Cascades,
}

assert_eq!(
  Lit::get_wgsl_bindings(),
  "@group(1) @binding(0) var albedo: texture_2d<f32>;\n\
   @group(1) @binding(1) var sun_near: texture_depth_2d_array;\n\
   @group(1) @binding(2) var sun_far: texture_depth_2d_array;\n"
);
```

## `ShaderPermutation`

Each field is a WGSL `override` constant named in upper case, set from the field's value when a pipeline is made. A field
is a `bool`, `u32`, `i32`, `f32` or any other `ShaderOverride`. A generic struct is refused.

```rust
use xrf_renderer_core::ShaderPermutation;

#[derive(ShaderPermutation)]
struct Shadowing {
  is_shadow: bool,
  cascade: u32,
}

let shadowing = Shadowing { is_shadow: true, cascade: 2 };

assert_eq!(shadowing.list_constants(), [("IS_SHADOW", 1.0), ("CASCADE", 2.0)]);
assert_eq!(Shadowing::get_wgsl_overrides(), "override IS_SHADOW: bool;
override CASCADE: u32;
");
```

## Checks

Run `cargo test --locked -p xrf-renderer-derive`. Each trybuild case in `tests/ui` is a refused form, with the diagnostic
it must produce in its `.stderr` file.
