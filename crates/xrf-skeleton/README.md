# xrf-skeleton

Skeleton data that several formats share, so that no single format crate owns it:

- **Motions.** A skinned OGF can embed its own motions, and an `.omf` file is nothing but a bank of them; both store the
  same two chunks.
- **Bone physics.** A bone's collision shape and joint are stored by both an OGF's IK data and an editable object's
  bone chunks.

This crate has no file type of its own. `xrf-ogf`, [xrf-omf](../xrf-omf/README.md) and
[xrf-editable-object](../xrf-editable-object/README.md) read through it, and [xrf-visual](../xrf-visual/README.md)
decodes and bakes the keys. Its types carry the `Skeleton` prefix, and error text names them that way.

## The motion bank

`SkeletonMotionBank` is a whole bank, the engine's `motions_value`: the parameters `version`, the bone partitions
(`parts`), and every `SkeletonMotion` in ordinal order. An `.omf` is nothing but one; a skinned OGF may embed one.

Both store it as two chunks, which the bank reads and writes together:

- `OGF_S_MOTIONS` (`MOTIONS_CHUNK_ID`, 14): a count child (0), then one keyed payload per motion (1 to N);
- `OGF_S_SMPARAMS` (`PARAMETERS_CHUNK_ID`, 15): the version, the partitions, and one definition per motion.

`read_from_chunks` requires both, as an `.omf` stores them. `read_embedded_from_chunks` answers `None` for neither, as
a skinned OGF without motions stores them, and refuses one without the other. `write_to` writes the payloads, then the
parameters, the order the SDK exports them in.

A read is refused when:

- the version is past `MAXIMUM_VERSION` (4);
- the count child disagrees with the payloads, a payload id is missing, or there are `MAXIMUM_MOTIONS` (`0x3FFF`) or
  more motions, which a motion id cannot address;
- the two chunks hold different numbers of motions.

Writing refuses the same limits, and marks for a version before `SkeletonMotionDefinition::MARKS_VERSION` (4).

The bank answers `get_bones_count` (the key runs each payload holds), `list_bone_names`, `list_motion_names`,
`find_motion` by name, and `count_diverging_labels`.

`SkeletonMotionFlag` names the bits of a definition's flags (`ESMFlags`): `mask`, `is_set_in`, `set_in` for the names a
word carries, and `unnamed_in` for bits no name claims.

### Edit motions

The bank edits its motions, each definition and payload together:

- `retain_motions` keeps the motions whose name a predicate accepts and answers how many it removed.
- `rename_motions` renames by an old-to-new map and answers how many it renamed.
- `duplicate_motion` appends a copy under a new name and answers it, for the caller to adjust: setting
  `SkeletonMotionFlag::StopAtEnd` makes it play once rather than loop.

Rules:

- A payload label follows a rename or copy only if it matched the old name; otherwise it stays as stored.
- If every `motion` field equals its ordinal, filtering and copying renumber them to keep it so; otherwise they are left
  alone.
- Renaming and copying fail when a new name would equal another motion's name ignoring case. `motions_value::load` maps
  motions by lowercased name and keeps the first, so the other would be unreachable. A collision already in the bank
  does not block an edit.
- A refused edit changes nothing.

### Motion identity

A `SkeletonMotion` is a `SkeletonMotionDefinition` and the `SkeletonMotionPayload` it plays. `motions_value::load` pairs
them by ordinal, definition `n` with payload chunk `n + 1`, and the bank pairs them the same way when it reads.

- `get_name` is the definition's name, the one the engine looks a motion up by.
- The payload's leading `label` is an authoring leftover, kept as is. `has_diverging_label` reports whether it no longer
  matches the name, ignoring ASCII case.
- The definition's `motion` field is kept but not used for pairing.

## Partitions, definitions and marks

### Partitions

`SkeletonPart` is a named partition and its bones, each a `SkeletonPartBone` of a `name` and the key `run` that drives
it. `list_bone_names` lists the names; `count_bones` totals them over a partition list.

A bone's run is its key run whatever order the partitions list it in: `motions_value::load` hands run `i` to the bone
stored with run `i`. So across all partitions each run appears exactly once. The parameters
bank refuses, on read and on write:

- a bone keyed by a run past the total;
- a bone keyed by a run another bone already holds;
- more than `MAXIMUM_PARTS` (4) partitions, the fixed array the engine fills.

### Definitions

`SkeletonMotionDefinition` holds a motion's name, flags (`SkeletonMotionFlag`), the bone or part it addresses, and its
speed, power, accrue and falloff as stored floats.

`CMotionDef::Load` keeps only quantized steps of each, so the stored floats are not what the engine plays with. The
engine's values are:

- `get_playback_speed`, the quantised speed, or `DEFAULT_SPEED` (1.0) where that comes to zero and the motion would
  never advance;
- `get_engine_accrue` and `get_engine_falloff`, widened by `BLEND_RANGE_EXTENSION` (1.5). A cycle's falloff at or above
  its accrue is replaced with one step under it (`is_falloff_replaced`), wrapping round when the accrue is zero.

A declared speed of 1.0 plays at 0.99947. `quantize` and `dequantize` expose the steps themselves.

### Marks

`SkeletonMotionMark` is a named run of `(from, to)` intervals, mostly foot contacts. Its name keeps the file's line
terminator, so a mark rewrites byte for byte.

## Decode a motion's keys

```rust
use xrf_skeleton::SkeletonMotionPayload;

fn main() -> xrf_error::XrfResult {
  // One bone held still: its flags (bit 1) say no rotation stream follows, so one quantised rotation and the bone's
  // offset are all its run stores.
  let mut keys: Vec<u8> = vec![0b10];

  for component in [0_i16, 0, 0, 32767] {
    keys.extend_from_slice(&component.to_le_bytes());
  }

  for offset in [0.0_f32, 1.5, 0.0] {
    keys.extend_from_slice(&offset.to_le_bytes());
  }

  let motion = SkeletonMotionPayload {
    label: "idle".into(),
    count: 45,
    keys,
  };
  let bones = motion.decode_bone_motions(1)?;

  assert_eq!(motion.get_duration_seconds(), 45.0 / SkeletonMotionPayload::SAMPLE_FPS);
  assert_eq!(bones[0].get_rotation(10).w, 1.0);
  assert_eq!(bones[0].get_translation(10).y, 1.5);

  Ok(())
}
```

`SkeletonMotionPayload` keeps the payload as stored: the label, the declared frame `count`, and the `keys`, one run per bone,
each starting with its own flags byte.

- `decode_bone_motions(bone_count)` dequantises them into one `SkeletonBoneMotion` per run: rotations as `xrf-math`'s
  `Quaternion`s, translations as vectors.
- A held bone stores one key however many frames the motion declares. `get_rotation` and `get_translation` clamp a
  frame to what a stream holds, so they accept any frame.
- Motions sample at a fixed `SkeletonMotionPayload::SAMPLE_FPS` (30); `get_duration_seconds` divides the frame count by it.

The payload stores no bone count; the caller supplies it, usually the partitions' total. Decoding fails:

- when the payload ends early;
- when bytes remain after the last bone (how a wrong bone count shows);
- when a keyed stream belongs to a motion declaring no frames;
- when a declared count could not fit the remaining bytes, checked before anything is reserved.

## A bone's physics

`SkeletonBoneShape` is the engine's `SBoneShape` (112 bytes):

- a `SkeletonBoneShapeKind` saying which shape the bone collides as: none, box, sphere or cylinder;
- flags, with `*_FLAG` constants (`sfNoPickable`, `sfRemoveAfterBreak`, `sfNoPhysics`, `sfNoFogCollider`);
- all three shapes ([xrf-math](../xrf-math/README.md)'s `Obb`, `Sphere` and `Cylinder`). The kind selects one; the
  engine keeps the other two as last edited.

`SkeletonJointKind` is the joint's `EJointType`. `SkeletonJointLimit` is one axis's `SJointLimit`: the range in
radians, `min` to `max`, and how it springs back.

Each kind keeps a number the engine does not name as `Unknown(n)`, so it writes back as stored.

How a joint is stored depends on the format:

- An OGF stores each limit negated, with its ends swapped, for the physics engine, and friction from record version 1
  (`xrf-ogf`'s `OgfJointIkData`).
- An editable object stores the authored limits, with friction and break limits in chunks of their own.

## Limits and fixtures

- Every list read checks its declared count against the bytes remaining before reserving memory.
- Every write refuses a count its format field cannot hold.
- The optional `fixtures` feature exports `SkeletonMotionDefinition::new_mock` and
  `SkeletonMotionFixture`, a stalker's motions keyed as the shipped banks key theirs, for dependants' tests and benches.

## Checks

Run `cargo test --locked -p xrf-skeleton` from the repository root.

The crate is grouped by what it holds: `src/bank/` for the paired bank, `src/parameters/` and `src/motions/` for its two
chunks, `src/physics/` for a bone's physics. Each re-exports its types, and the crate root re-exports them flat.

Sources: the [bank](src/bank/skeleton_motion_bank.rs), [parameters chunk](src/parameters/skeleton_motion_parameters_chunk.rs),
[motions chunk](src/motions/skeleton_motions_chunk.rs), [definition](src/parameters/skeleton_motion_definition.rs),
[payload and key decoding](src/motions/skeleton_motion_payload.rs), [partition](src/parameters/skeleton_part.rs),
[mark](src/parameters/skeleton_motion_mark.rs), and the [bone shape](src/physics/skeleton_bone_shape.rs).
