# xray-chunk

Reads and writes X-Ray binary chunks, the framing most engine formats share: a `u32` ID, a `u32` payload size, then the
payload bytes. Children nest inside a parent's payload. The crate also holds what formats share inside a payload: how
the math types are stored.

## Write and read a chunk

```rust
use xray_chunk::{ChunkReader, ChunkWriter};

fn main() -> xrf_error::XrfResult {
  let mut writer = ChunkWriter::new();
  writer.buffer.extend_from_slice(b"data");

  let bytes = writer.flush_chunk_into_buffer(7)?;

  let mut root = ChunkReader::from_vec(bytes)?;
  let mut child = root.read_child_by_index(0)?;

  assert_eq!(child.id, 7);
  assert_eq!(child.read_remaining()?, b"data");

  Ok(())
}
```

The outer reader spans the whole buffer. `read_child_by_index` takes a position among the children, here `0`, not the
stored ID, here `7`.

## Sources and readers

| Constructor   | Source                                                 |
| ------------- | ------------------------------------------------------ |
| `from_vec`    | Owned bytes                                            |
| `from_shared` | An `Arc<Vec<u8>>`, so several passes share one buffer  |
| `from_bytes`  | A slice, copied                                        |
| `from_source` | An `InMemoryChunkDataSource`                           |
| `from_slice`  | A window of a file                                     |
| `from_path`   | A path, read positionally rather than holding the file |
| `from_file`   | A file, loaded whole into memory                       |

Every constructor rejects an empty source; an empty child chunk is ordinary.

Reading:

- **Children.** `read_children` and `ChunkIterator` list them; `ChunkReader::find_required_by_id`, `find_optional_by_id`
  and the `find_one_of_*` forms pick one by stored ID, the latter in an order of preference. `ChunkSizePackedIterator`
  walks `[size][content]` records, where each size counts its own four bytes.
- **Optional chunks.** `read_optional_xr_by_id` (a typed record) and `read_optional_by_id` (any read) give `None` for an
  absent chunk and an error for a malformed one.
- **Single values.** `read_u8_payload`, `read_u32_payload`, `read_w1251_string_payload` and their kin read a chunk that
  holds one value, and fail when bytes remain after it.
- **Runs of bytes.** `read_remaining_with`, `read_with` and a source's `read_at_with` decode bytes without keeping them.
  An in-memory source lends them in place; any other reads them into a buffer first.
- **Arrays.** `read_records` (a count), `read_remaining_records` (the rest of the chunk) and `write_records` handle
  fixed-size records in one pass, about 9 times faster than field by field. The record type implements
  `ChunkRecord<SIZE>`, as `u16`, `u32`, `f32` and `Vector3d<f32>` already do.
- **Typed payloads.** A format implements `ChunkReadWrite`, or `ChunkReadWriteList` and `ChunkReadWriteOptional` for
  repeated or absent values; `read_xr`, `write_xr` and their list and optional forms call it.

Writing: build a payload in a `ChunkWriter`, then place it in its parent framed with `flush_chunk_into(&mut parent, id)`
or raw with `flush_raw_into`. `ChunkWriter::write_framed` frames bytes already held. `into_bytes` takes a root's bytes.

`read_children` consumes the children from the start; `list_children` reads through a clone and leaves the cursor. Each
child is a window of its parent's source. In-memory windows share one buffer, so slicing and cloning do not copy, and an
in-memory child's `position` and cursor count from its parent window's start, not the file's.

## Framing and typed payloads

`ChunkWriter` buffers the payload, and its flush methods read that buffer without clearing it, so clear it or create
another writer for the next payload. A payload larger than a `u32` can declare is refused.

Every X-Ray format is little-endian. `XrayRead` and `XrayWrite` read and write each number width on any reader or
writer, `ChunkReader` and `ChunkWriter` among them; [xrf-bytes](../xrf-bytes/README.md)'s `LittleEndian` does the same
at the front of a byte slice.

Strings are null-terminated Windows-1251, read up to 10,240 bytes unless a `_limited` form gives another bound. No byte
order mark is looked for: a string opening on `EF BB BF` reads as `п»ї` and writes back as the same bytes.

- `read_w1251_line` reads a value ended by any run of `\r` and `\n`. Its `ChunkLine` carries that terminator, so
  `write_w1251_line` puts back exactly what the file held.
- `read_f32_q16` and `write_f32_q16` handle a float quantized into a `u16` over a given range. A write clamps to the
  range, and only the bytes, not the float, survive a round trip.

## Values as bytes and as fields

The engine's `NET_Packet` writes each value through a primitive (`w_u16`, `w_float`, `w_vec3`, `w_stringZ`). With an ini
stream attached it also saves one field per primitive, which is how the Level Editor keeps an entity's spawn data.
`ChunkFieldWriter` and `ChunkFieldReader` are those primitives. They include the position (`w_tell`), a `u16` patch
(`w_seek`), the end (`r_eof`), and `is_field_form` (`inistream != nullptr`) for a value the engine writes differently to
an ini stream.

- `ChunkWriter` and `ChunkReader` implement the traits as bytes.
- `ChunkFieldRecorder` records each value as a `ChunkField` of its `ChunkFieldKind`; `ChunkFieldReplay` reads them back
  from any `ChunkFieldSource`. Both count the bytes the values would take, so a size or marker taken from their position
  matches the byte form.
- In the field form, a patch leaves recorded fields as written, raw bytes make no field and are refused unless empty,
  and `reserve_declared` does not check its count.
- A type implementing `ChunkFieldReadWrite` (or its `List` and `Optional` forms) gets `ChunkReadWrite` (or the matching
  form) from a blanket impl, so its two forms cannot drift apart.

The traits share method names with `XrayRead` and `XrayWrite` (`write_u16`), so a file using both on a `ChunkWriter`
calls one through its trait.

## Math types and AI node positions

[xrf-math](../xrf-math/README.md)'s vectors, matrices, shapes and `Color` implement `ChunkFieldReadWrite`, so `read_xr`
and `write_xr` take them. `Vector3d` is a `ChunkRecord` too, for arrays such as a collision form's vertices.

`AiNodePosition` is a node as the AI map tool's part and `build.aimap` keep it: its cell along x and z in patches from
the world origin, and its height packed across a box's height. `level.ai` packs heights by the same rule over its own
extent. `unpack_height` divides as the SDK does; `unpack_height_as_built` multiplies by a reciprocal as the shipped game
does, which can differ by an ulp.

## Layout of a container

`ChunkLayout` lets a format that finds chunks by id rewrite a file byte for byte. It keeps the children's stored order
and, as `ChunkPayload`s (id and bytes), every child no field takes.

- `ChunkLayout::read` hands each child to a closure that folds it into a field and answers `true`, or answers `false` to
  keep it.
- `ChunkLayout::write` takes the format's children encoded into a `ChunkSequence` and writes them in the stored order,
  each id taking the first unwritten child with that id, then the rest, kept children last.
- A default layout keeps nothing and writes the format's own order.

## Errors, trailing bytes and compressed chunks

Empty sources, missing required children, incomplete headers, sizes reaching past the source, and reads outside the
remaining budget return errors. `ensure_read` fails when a reader has bytes left, which proves a whole payload was
consumed.

`read_children` fails on the first malformed header. `read_children_with_trailing` returns `ChunkChildren`: the
well-formed children and, where the walk stopped early, a `ChunkTrailing` with the unaccounted bytes and the error a
strict walk would raise.

A chunk whose ID carries `CHUNK_ID_COMPRESSED_MASK` (bit 31) holds a compressed payload, which ordinary child reads
reject. `read_children_including_compressed` returns the marked ID and the stored bytes without decoding them;
[xray-lzhuf](../xray-lzhuf/README.md) is X-Ray's codec for them.

## Counts and sizes a file declares

A count read from a file is untrusted: `ChunkReader::reserve_declared(count, min_record_size, what)` reserves for one
after checking it against the reader's remaining bytes. `DeclaredCount`, the same check against any budget, and
`FormatWidth`, which narrows a length on write, are [xrf-bytes](../xrf-bytes/README.md)'s.

`NamedFlag` names one bit of a format's flag word; `NamedFlag::list_set_names` names those a stored word sets.

## Checks

Run `cargo test --locked -p xray-chunk` from the repository root. Typed format tests belong to the crate implementing
the payload; this crate checks framing, boundaries, sources and primitive I/O.
