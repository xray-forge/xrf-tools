# xrf-omf

Reads, edits and writes `.omf` motion libraries: the shared animation banks a skinned visual references by name, such
as a weapon's hand animations or a stalker's walk cycles.

`OmfFile` holds one `SkeletonMotionBank`, which [xrf-skeleton](../xrf-skeleton/README.md) owns and a self-animated OGF
also embeds. The CLI's `omf` commands, the weapon, HUD animation and mesh verifiers, and the editor's model viewer
and archive describer read banks through it.

## Read, edit and write a bank

```rust
use xrf_omf::OmfFile;
use xrf_skeleton::{
  SkeletonMotion, SkeletonMotionBank, SkeletonMotionDefinition, SkeletonMotionFlag, SkeletonMotionPayload, SkeletonPart,
  SkeletonPartBone,
};

fn main() -> xrf_error::XrfResult {
  let mut file = OmfFile {
    bank: SkeletonMotionBank {
      version: 4,
      parts: vec![SkeletonPart {
        name: "default".into(),
        bones: vec![SkeletonPartBone {
          name: "bip01".into(),
          run: 0,
        }],
      }],
      motions: vec![SkeletonMotion {
        definition: SkeletonMotionDefinition {
          name: "pm_idle".into(),
          flags: 0,
          bone_or_part: 0,
          motion: 0,
          speed: 1.0,
          power: 1.0,
          accrue: 2.0,
          falloff: 2.0,
          marks: Vec::new(),
        },
        payload: SkeletonMotionPayload {
          label: "pm_idle".into(),
          count: 1,
          keys: vec![0; 5],
        },
      }],
    },
  };

  file.bank.duplicate_motion("pm_idle", "pm_idle_bore")?.definition.flags |= SkeletonMotionFlag::StopAtEnd.mask();

  let mut bytes: Vec<u8> = Vec::new();
  file.write_to(&mut bytes)?;

  let restored = OmfFile::read_from_bytes(bytes)?;

  assert_eq!(restored.bank.list_motion_names().collect::<Vec<_>>(), ["pm_idle", "pm_idle_bore"]);
  assert!(restored.bank.find_motion("pm_idle_bore").is_some_and(|motion| {
    let plays_once: bool = SkeletonMotionFlag::StopAtEnd.is_set_in(motion.definition.flags);

    motion.definition.motion == 1 && plays_once && motion.payload.label == "pm_idle_bore"
  }));

  Ok(())
}
```

- Read with `read_from_path`, `read_from_file`, `read_from_bytes` (for an archived entry), `read_from_chunk`, or
  `read_from_chunks` over children already read.
- Write with `write_to_path`, which creates missing parent directories, or `write_to` for any writer.

An `.omf` is exactly the bank's two top-level chunks, the motion payloads (ID 14) then the parameters (ID 15), and
nothing else. How a bank pairs them, names its motions, lists its bones and edits its motions is
[xrf-skeleton's](../xrf-skeleton/README.md#the-motion-bank).

## Errors

Reads reject:

- a file that cannot be opened;
- a number of top-level chunks other than two, or a missing chunk;
- a parameters version newer than 4;
- unequal definition and payload counts;
- 16383 motions or more, more than a motion id can address.

Like the engine, reads accept every older version (marks are read from version 4 on) and find each payload by its chunk
id, one more than its index, rather than by position.

Writes reject too many motions and versions newer than 4.

Two shipped extended tree HUD banks are truncated and refuse to read.

## Checks

Run `cargo test --locked -p xrf-omf` from the repository root. See the [file](src/omf_file.rs).
