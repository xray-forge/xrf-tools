# xray-skeleton

Skeleton data shared by several formats:

- **Motions.** A skinned OGF can embed its own motions, and an `.omf` file is a bank of them. Both store the same two
  chunks.
- **Bone physics.** The collision shape and joint of a bone are stored by an OGF's IK data and by an editable object's
  bone chunks.

The crate has no file type of its own. `xray-ogf`, [xray-omf](../xray-omf/README.md) and
[xray-editable-object](../xray-editable-object/README.md) read through it, and
[xrf-skeleton-xray-import](../xrf-skeleton-xray-import/README.md) turns what they read into the game's own skeletons and
clips.

## The motion bank

`SkeletonMotionBank` is the engine's `motions_value`: the parameters `version`, the bone partitions (`parts`), and every
`SkeletonMotion` in ordinal order. It is read and written as two chunks together:

- `OGF_S_MOTIONS` (`MOTIONS_CHUNK_ID`, 14): a count child (0), then one keyed payload per motion (1 to N);
- `OGF_S_SMPARAMS` (`PARAMETERS_CHUNK_ID`, 15): the version, the partitions, and one definition per motion.

`read_from_chunks` requires both, as an `.omf` stores them. `read_embedded_from_chunks` returns `None` for neither, as
in a skinned OGF without motions, and refuses one without the other. `write_to` writes the payloads, then the
parameters, in the SDK's export order.

A read is refused when:

- the version is past `MAXIMUM_VERSION` (4);
- the count child disagrees with the payloads, a payload id is missing, or there are `MAXIMUM_MOTIONS` (`0x3FFF`) or
  more motions, which a motion id cannot address;
- the two chunks hold different numbers of motions.

Writing refuses the same limits, and marks for a version before `SkeletonMotionDefinition::MARKS_VERSION` (4).

### Edit motions

`retain_motions` filters motions by name, `rename_motions` renames them by an old-to-new map, and `duplicate_motion`
appends a copy under a new name. Each edits definition and payload together:

- A payload label follows a rename or copy only if it matched the old name.
- If every `motion` field equals its ordinal, filtering and copying renumber them. Otherwise they are left alone.
- Renaming and copying fail when a new name would equal another motion's name ignoring case. `motions_value::load` maps
  motions by lowercased name and keeps the first, so the other would be unreachable. A collision already in the bank
  does not block an edit.
- A refused edit changes nothing.

### Motion identity

A `SkeletonMotion` is a `SkeletonMotionDefinition` and the `SkeletonMotionPayload` it plays. As in
`motions_value::load`, definition `n` pairs with payload chunk `n + 1`, and the definition's `motion` field is kept but
not used for pairing.

The engine looks a motion up by the definition's name (`get_name`). The payload's leading `label` is an authoring
leftover, kept as is, and `has_diverging_label` reports whether it no longer matches the name, ignoring ASCII case.

## Partitions, definitions and marks

`SkeletonPart` is a named partition of `SkeletonPartBone`s, each with a `name` and the key `run` that drives it.
`motions_value::load` hands run `i` to the bone stored with run `i`, whatever the order of the bones. The bank refuses,
on read and on write:

- a bone keyed by a run past the total, or by a run another bone already holds;
- more than `MAXIMUM_PARTS` (4) partitions, the fixed array the engine fills.

`SkeletonMotionDefinition` holds a motion's name, flags (`SkeletonMotionFlag`, the engine's `ESMFlags`), the bone or
part it addresses, and its speed, power, accrue and falloff as stored floats. `CMotionDef::Load` keeps only quantised
steps of each, so the engine plays with other values:

- `get_playback_speed` is the quantised speed, or `DEFAULT_SPEED` (1.0) where that comes to zero and the motion would
  never advance. A declared speed of 1.0 plays at 0.99947.
- `get_engine_accrue` and `get_engine_falloff` are widened by `BLEND_RANGE_EXTENSION` (1.5). A cycle's falloff at or
  above its accrue is replaced with one step under it (`is_falloff_replaced`), wrapping round when the accrue is zero.

`SkeletonMotionMark` is a named run of `(from, to)` intervals, mostly foot contacts. Its name keeps the file's line
terminator, so a mark rewrites byte for byte.

## Decode a motion's keys

```rust
use xray_skeleton::SkeletonMotionPayload;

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

`SkeletonMotionPayload` keeps the label, the declared frame `count` and the `keys` as stored, one run per bone, each
starting with its own flags byte. Motions sample at a fixed `SAMPLE_FPS` (30).

`decode_bone_motions(bone_count)` dequantises the runs into `SkeletonBoneMotion`s of rotations and translations. A held
bone stores one key however many frames the motion declares, so `get_rotation` and `get_translation` accept any frame
and clamp it to the stream.

The payload stores no bone count, so the caller supplies it, usually the total of the partitions. Decoding fails:

- when the payload ends early;
- when bytes remain after the last bone (how a wrong bone count shows);
- when a keyed stream belongs to a motion declaring no frames;
- when a declared count could not fit the remaining bytes, checked before anything is reserved.

## A bone's physics

`SkeletonBoneShape` is the engine's `SBoneShape` (112 bytes): a `SkeletonBoneShapeKind` (none, box, sphere or cylinder),
flags with `*_FLAG` constants, and all three shapes from [xrf-math](../xrf-math/README.md). The kind selects one, and
the engine keeps the other two as last edited.

`SkeletonJointKind` is the joint's `EJointType`. `SkeletonJointLimit` is one axis's `SJointLimit`: the range in radians,
`min` to `max`, and how it springs back. Each kind keeps a number the engine does not name as `Unknown(n)`, so it writes
back as stored.

The two formats store a joint differently:

- An OGF stores each limit negated, with its ends swapped, for the physics engine, and friction from record version 1
  (`xray-ogf`'s `OgfJointIkData`).
- An editable object stores the authored limits, with friction and break limits in chunks of their own.

## Checks

Every list read checks its declared count against the bytes remaining before reserving memory, and every write refuses a
count its format field cannot hold.

Run `cargo test --locked -p xray-skeleton` from the repository root. The `fixtures` feature exports
`SkeletonMotionDefinition::new_mock` and `SkeletonMotionFixture`, a stalker's motions keyed as the shipped banks key
theirs, for the tests and benches of dependants.
