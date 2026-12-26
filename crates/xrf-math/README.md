# xrf-math

The engine's basic math types, as the format crates read and write them.

| Type                                | Engine                                 | Bytes                 |
| ----------------------------------- | -------------------------------------- | --------------------- |
| `Vector2d`                          | `Fvector2`                             | 8                     |
| `Vector3d`                          | `Fvector`                              | 12                    |
| `Matrix4x4`                         | `Fmatrix`                              | 64                    |
| `Affine3d`                          | `Fmatrix`, without its fourth column   | 48                    |
| `Quaternion`                        | `Fquaternion`                          | —                     |
| `Color`                             | `Fcolor`                               | 16                    |
| `Aabb`, `Obb`, `Sphere`, `Cylinder` | `Fbox`, `Fobb`, `Fsphere`, `Fcylinder` | see [Shapes](#shapes) |
| `Rect`                              | `Frect`, `Irect`, as a corner and size | —                     |
| `AiNodePosition`                    | `SNodePositionOld`                     | 6                     |

It also holds the engine's float epsilons and the display-colour helpers.

- Formats use these types rather than their own tuples or structs.
- Every type stored as floats reads and writes through `xrf_chunk::ChunkReadWrite`.
- All serialize with Serde in camelCase.

## Read, write and transform

```rust
use xrf_chunk::{ChunkReadWrite, ChunkReader, ChunkWriter, InMemoryChunkDataSource};
use xrf_math::{Matrix4x4, Vector3d};

fn main() -> xrf_error::XrfResult {
  // Doubles x, then moves by (10, 20, 30): row major, with the translation in the fourth row.
  let matrix: Matrix4x4 = Matrix4x4 {
    values: [
      2.0, 0.0, 0.0, 0.0, //
      0.0, 1.0, 0.0, 0.0, //
      0.0, 0.0, 1.0, 0.0, //
      10.0, 20.0, 30.0, 1.0,
    ],
  };
  let point: Vector3d = Vector3d::new(1.0, 2.0, 3.0);

  assert_eq!(matrix.transform_point(&point), Vector3d::new(12.0, 22.0, 33.0));
  assert_eq!(matrix.transform_direction(&point), Vector3d::new(2.0, 2.0, 3.0));

  let mut writer: ChunkWriter = ChunkWriter::new();

  matrix.write(&mut writer)?;
  assert_eq!(writer.bytes_written() as u64, Matrix4x4::SERIALIZED_SIZE);

  let mut reader: ChunkReader<InMemoryChunkDataSource> = ChunkReader::from_bytes(&writer.buffer)?;

  assert_eq!(Matrix4x4::read(&mut reader)?, matrix);

  Ok(())
}
```

## Vectors

`Vector3d<T = f32>` and `Vector2d<T = f32>` hold named components in `f32` or `f64`; the `Real` trait is sealed to those
two. Only `f32` vectors have a stored form (`ChunkFieldReadWrite`, `ChunkRecord`) and the engine's bit-exact routines
(`exact_normalize`, the compressed normals).

- A default type parameter takes no part in inference. Where nothing else fixes the type, name it:
  `Vector3d::<f32>::ZERO.normalize_or_zero()`.
- `Vector3d` operators work on references: `&a + &b`, `&a - &b`, `&a * 2.0`, `&a / 2.0`, `-&a`, `sum += &a`.
- `normalize` and `normalize_safe` are the engine's; `normalize_or_zero` returns zero for a zero vector.
- `Vector3d` converts from `[f32; 3]` and `(f32, f32, f32)`.
- `Display` writes `x,y,z` or `x,y`. `FromStr` parses it back, allowing whitespace around numbers, and fails with
  `XrfError::Invalid`.

`from_compressed_normal` and `to_compressed_normal` are `pvDecompress` and `pvCompress`, the 16-bit normal in which an
AI node stores its plane. They compute as SDK 0.7's xrCore does: all 65,536 values round trip through decompression,
normalisation and compression as SDK 0.7's xrAI saves them.

## Matrices and rotation

`Matrix4x4` is the engine's full `Fmatrix`: sixteen `f32`s, row major, with the translation in the fourth row
(`Fmatrix::c`).

- `transform_point` applies the translation; `transform_direction` uses only the upper three rows, so directions and
  normals are not moved.
- `multiply` is `Fmatrix::mul`, the inner matrix applied first. It sums in the engine's order, so the result has
  identical bits, signs of zeros included.
- `IDENTITY`, `from_translation`, `from_scale` and `From<&Affine3d>` build matrices with a fourth column of
  `0, 0, 0, 1`. `to_affine` and `get_fourth_column` split one back.

`Affine3d` is the same matrix as `NET_Packet::w_matrix` writes it: rows `i`, `j`, `k`, `c` as `x_axis`, `y_axis`,
`z_axis` and `translation`, with the fourth column fixed at `0, 0, 0, 1` and not stored. A spawn shape's box is one.

Where the engine reads `sizeof(Fmatrix)`, use `Matrix4x4`. `Affine3d` reads only 48 of the 64 bytes and may still
parse, misaligning every later read.

`Quaternion` holds `x`, `y`, `z`, then `w`. Skeleton motions quantise rotations, so `xrf-skeleton` decodes each key
into one.

## Shapes

Each lays out as the engine's own type, field by field in the engine's order:

| Type       | Engine      | Fields                                                                 | Bytes |
| ---------- | ----------- | ---------------------------------------------------------------------- | ----- |
| `Aabb`     | `Fbox`      | `min`, `max`                                                           | 24    |
| `Obb`      | `Fobb`      | `rotation` (`m_rotate`, rows are its axes), `center`, `half_extents`   | 60    |
| `Sphere`   | `Fsphere`   | `center` (`P`), `radius` (`R`)                                         | 16    |
| `Cylinder` | `Fcylinder` | `center`, `direction`, `height` (full height along the axis), `radius` | 32    |

A shape carries no coordinate space; the type that holds one states it.

`Aabb::from_points` returns `None` for no points, where the engine leaves an inverted box. To grow a box point by point,
start with `of_point` and call `include_point` (`Fbox::modify`). `merge` and `transform` match `Fbox::merge` and
`Fbox::xform`, equal sides and signs of zeros included.

## AI node positions

`AiNodePosition` is a node as the AI map tool's part and `build.aimap` keep it: its cell along x and z in patches from
the world origin, and its height packed across a box's height. `level.ai` packs heights by the same rule over its own
extent. `unpack_height` divides as the SDK does; `unpack_height_as_built` multiplies by a reciprocal as the shipped game
does, which can differ by an ulp.

## Epsilons and colour

- `EPS_S` (`0.0000001`), `EPS` (`0.00001`) and `EPS_L` (`0.001`) are the engine's epsilons. Never redefine one locally;
  give it a name that says what it means there: `const GROWTH: f32 = EPS_L`. A value the engine writes as a literal
  stays a literal. The UI has the same constants in `@xrf/math`.
- `Color` is four `f32`s stored red, green, blue, alpha, not a packed four-byte `D3DCOLOR`.
- `srgb_decoded` and `srgb_encoded` convert a display colour to linear light and back, with the sRGB reference display's
  2.2 power. `luminance` weights linear light by Rec. 709. They match the renderer's `common/srgb.wgsl` and
  `common/luminance.wgsl`.

## Runtime math and SIMD

`xrf_math::glam` is the math every runtime crate computes with (`Vec3`, `Mat4`, `Quat` and the rest); only this crate
depends on `glam`. `Vector3d` and `Vector2d` convert to and from its `f32` and `f64` vectors with `From`, component by
component and in the same space. Convert through it rather than by components.

`xrf_math::simd` re-exports [`fearless_simd`](https://docs.rs/fearless_simd) for the few loops worth vectorizing by
hand.

- Enter a kernel with `dispatch!(Level::new(), simd => kernel(simd, ..))` and mark it `#[inline(always)]`. Without the
  attribute it compiles without the processor's vector instructions.
- Measure such a loop in a built program, not only in its bench. A program linked at `opt-level = "s"` auto-vectorizes
  no plain loop, whatever level the loop's crate is built at; a bench vectorizes them all.
- Keep the operations and their order so the result stays bit-identical: `a * b + c` stays two roundings.

## Features

- `typescript-bindings` derives Specta types for every type except `Matrix4x4`.
- `fixtures` exports `Vector3d::new_mock()` for dependants' tests.

## Checks

Run `cargo test --locked -p xrf-math` from the repository root.
