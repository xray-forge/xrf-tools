# xray-thm

Reads, edits and writes `.thm` texture descriptors: the file beside a texture that says how the converter builds it,
what the engine loads it as, and which bump pair goes with it. It is the SDK's `STextureParams` wrapped in an
`ETextureThumbnail`.

`ThmFile` holds one. The SDK's other thumbnails share the extension and are read here too.
[xrf-material-xray-import](../xrf-material-xray-import/README.md) resolves what a descriptor makes the renderer bind,
and [xray-texture-build](../xray-texture-build/README.md) builds a texture from one.

## Read and write a descriptor

```rust
use xray_thm::{ThmBumpChunk, ThmBumpMode, ThmFile, ThmTextureType};

fn main() -> xrf_error::XrfResult {
  let mut descriptor = ThmFile::new_texture();

  descriptor.bump = Some(ThmBumpChunk {
    mode: ThmBumpMode::Use,
    name: "wpn\\wpn_ak74_bump".into(),
    ..ThmBumpChunk::default()
  });

  let bytes = descriptor.write_to_bytes()?;
  let restored = ThmFile::read_from_bytes(bytes.clone())?;

  assert_eq!(restored, descriptor);
  assert_eq!(restored.write_to_bytes()?, bytes);
  assert_eq!(restored.used_bump_name(), Some("wpn\\wpn_ak74_bump"));

  // The engine skips a bump map's own descriptor whole, whatever its bump chunk declares.
  descriptor.texture_type = Some(ThmTextureType::BumpMap);
  assert!(!descriptor.is_described_by_engine());

  Ok(())
}
```

- Read with `read_from_path`, `read_from_file`, `read_from_bytes` (for an archived entry), or `read_from_chunk`.
- Write with `write_to_path` (creates missing parent directories), `write_to_bytes`, or `write_to` for any writer.
- `ThmFile::new_texture` has the values the SDK starts a new descriptor with; `ThmFile::default` has no chunks at all.

### Change the texture type

`change_texture_type` sets the type the way the SDK's editor does (`STextureParams::OnTypeChange`). Assigning
`texture_type` directly changes nothing else.

| New type   | Also changes                                                        |
| ---------- | ------------------------------------------------------------------- |
| Bump map   | Loses its mip maps                                                  |
| Normal map | Gains mip maps, the Kaiser filter and RGBA; loses implicit lighting |
| Terrain    | Loses its mip maps, becomes implicitly lit and DXT1                 |

Normal map and terrain also drop the flags only the converter's colour path reads.

### Edit a descriptor's fields

`ThmTextureEdit` names the fields to set and leaves the others alone:

- `apply_to` sets them on a `ThmFile`, exactly as named: a new type does not bring the changes above.
- `rewrite` sets them in a file's bytes and keeps every other byte. It returns `None` for a descriptor the writer would
  not reproduce byte for byte, such as one whose chunks are not in the order below.
- `set_flags` and `cleared_flags` are masks, so bits the SDK has no name for can be changed too.

## Chunks and preservation

Each known chunk is an optional field, `None` when the file lacks it; an absent chunk is not written back.

| Field                 | Chunk    | Contents                                                             |
| --------------------- | -------- | -------------------------------------------------------------------- |
| `version`             | `0x0810` | Descriptor version; the engine accepts only `VERSION` (`0x0012`)     |
| `thumbnail`           | `0x0811` | The preview picture, copied as stored, its compression mark kept     |
| `thumbnail_type`      | `0x0813` | What the thumbnail describes; `1` is a texture                       |
| `texture_param`       | `0x0812` | `ThmTextureParamChunk`: format, flag word, colours, mip filter, size |
| `texture_type`        | `0x0814` | `ThmTextureType`: image, cube map, bump map, normal map, terrain     |
| `detail`              | `0x0815` | `ThmDetailChunk`: detail texture name and scale                      |
| `material`            | `0x0816` | `ThmMaterialChunk`: lighting model and weight                        |
| `bump`                | `0x0817` | `ThmBumpChunk`: virtual height, `ThmBumpMode`, bump texture name     |
| `ext_normal_map_name` | `0x0818` | A normal map the generator uses instead of deriving one              |
| `fade_delay`          | `0x0819` | The mip level the converter starts fading from                       |

The writer emits them in that order (the SDK's save order, not numeric order), and a descriptor in that order is
rewritten byte for byte. Whatever has no field is kept too:

- `extra` keeps unknown IDs and second copies of a known one (the engine reads only the first), written last.
- `trailing` keeps bytes a chunk holds past its fields, written back after those fields.
- `ThmFormat`, `ThmMipFilter`, `ThmTextureType`, `ThmBumpMode` and `ThmMaterial` keep an unnamed value as
  `Unknown(raw)`, and `ThmTextureFlags::unnamed` reports unnamed flag bits.

## What the engine reads

Only part of a descriptor matters at runtime:

- `is_described_by_engine` is the engine's type gate. A cube map or bump map descriptor contributes nothing, however
  complete its bump chunk. A file without a type chunk counts as an image.
- `used_bump_name` is the bump name only when the mode is `Use` or `UseParallax` and the name is not empty.
- `used_detail_usage` is the detail association only when a detail is named and the flag word sets diffuse or bump
  detail.
- `is_supported_version` and `is_texture_thumbnail` say whether the engine loads the file as a texture descriptor. Both
  accept a file lacking the chunk.

## Previews

`ThmThumbnailChunk::decode` turns the stored preview into a 128 × 128 RGBA image. The SDK's layout is `D3DCOLOR` pixels
as B, G, R, A bytes, bottom row first, compressed with LZHUF when the chunk carries the compression mark. `encode` does
the reverse and always compresses. Both refuse a picture or payload of any other size.

## Other thumbnails

The SDK also writes `.thm` files for objects, object groups and sounds. `ThmKind::detect` says which reader a file
takes, or none for a pair of version and type no SDK reader accepts. Both chunks matter: a group carries the object's
type, and an object's parameter chunk reuses the id of a texture's material chunk.

| Kind      | Reader          | Version  | Type | Fields                                                                 |
| --------- | --------------- | -------- | ---- | ---------------------------------------------------------------------- |
| `Texture` | `ThmFile`       | `0x0012` | `1`  | As above                                                               |
| `Object`  | `ThmObjectFile` | `0x0012` | `0`  | Preview; face and vertex counts in `0x0816`                            |
| `Group`   | `ThmGroupFile`  | `0x0001` | `0`  | Preview; the object names in `0x0001`                                  |
| `Sound`   | `ThmSoundFile`  | `0x0014` | `2`  | Quality, distances and game type in `0x1000`; base volume, AI distance |

- The object, group and sound readers refuse a file of another kind and require their parameter chunk.
- Older sounds lack the base volume (`0x1001`) and AI distance (`0x1002`) chunks. `get_base_volume` and
  `get_max_ai_distance` fall back as the SDK does: to `1`, and to the maximum distance.
- Each reader keeps unknown chunks and trailing bytes, as `ThmFile` does.

No game ships these thumbnails; they exist only in the SDK's rawdata. The readers are checked against the SDK's source
and synthetic files.

## Errors

Reads reject a file that cannot be opened, and a known chunk too short for its fields.

`ThmFile` does not reject another version or thumbnail type; check `is_supported_version` and `is_texture_thumbnail`,
or `ThmKind::detect`.

## Checks

Run `cargo test --locked -p xray-thm` from the repository root.
