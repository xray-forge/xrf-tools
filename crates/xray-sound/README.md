# xray-sound

What X-Ray keeps about its sounds: the parameters in a sound's first comment, and the reverb presets of
`senvironment.xr`. The audio itself is [xrf-sound](../xrf-sound/README.md)'s.

| Type                   | Does                                                                 |
| ---------------------- | -------------------------------------------------------------------- |
| `SoundFile`            | Reads a sound's headers and X-Ray parameters; writes new parameters  |
| `XraySoundParameters`  | The parameters: distances, volume and meaning to the AI              |
| `SoundEnvironmentFile` | Reads, edits and writes `senvironment.xr`, the reverb preset library |

## Read sound metadata

```rust,no_run
use xray_sound::{SoundFile, SoundMetadata};

fn main() -> xrf_error::XrfResult {
  let sound = SoundFile::read_from_path("gamedata/sounds/weapons/shot.ogg")?;

  println!("{} channels for {:?}", sound.vorbis.channels, sound.vorbis.get_duration());

  match sound.metadata {
    SoundMetadata::EngineDefaults => println!("Uses engine sound parameters"),
    SoundMetadata::XRay { version, parameters } => {
      println!("{version:?}: maximum distance {}", parameters.max_distance);
    }
  }

  Ok(())
}
```

The strict reads also decode the audio, as `VorbisFile`'s do. `read_parameters_from_head` needs only the sound's first
8 KB.

## X-Ray parameters

The first Vorbis comment holds a little-endian `u32` version, then that version's fields. `SoundMetadata::XRay` carries
the version (`V1`, `V2` or `V3`) and the `XraySoundParameters`: minimum distance, maximum distance, base volume, game
type, and maximum AI distance.

- Version 1 stores no base volume; it reads as 1.0.
- Versions 1 and 2 store no maximum AI distance; it reads as the maximum distance.

`SoundMetadata::EngineDefaults` means the engine applies its built-in parameters, because the sound has no comment, a
first comment of an unknown version, or one cut short (a modpack's re-encoded sounds carry two bytes, which the engine
reads past). `get_parameters` returns the parameters the sound plays with either way.

`XraySoundGameType` is the sound's meaning to the AI, an `ESoundTypes` mask. A mask the SDK's sound editor does not name
reads as `Unknown` and is written back unchanged.

## Edit sound parameters

`SoundFile::write_parameters` returns a sound's bytes with new parameters, in the version 3 block the SDK's
`MakeGameSound` writes.

- A first comment that is an X-Ray block is replaced. Any other first comment, and every later one, follows the new
  block.
- Audio packets and their granule positions are kept; the pages are laid out again.
- `XraySoundParameters::validate` refuses what the engine refuses to load.
- `clamp` limits each value to the range the SDK's sound editor offers, and the maximum AI distance to the maximum
  distance.

```rust,no_run
use xray_sound::{SoundFile, XraySoundGameType};

fn main() -> xrf_error::XrfResult {
  let bytes: Vec<u8> = xrf_fs::read("gamedata/sounds/weapons/shot.ogg")?;
  let mut parameters = SoundFile::read_from_bytes(&bytes)?.metadata.get_parameters();

  parameters.max_distance = 150.0;
  parameters.game_type = XraySoundGameType::WeaponShooting;
  parameters.clamp();

  xrf_fs::write("shot.ogg", SoundFile::write_parameters(&bytes, &parameters)?)?;

  Ok(())
}
```

The SDK's sound thumbnails, which keep the parameters beside a source `.wav` before encoding, are not read here.

## Sound environments

`SoundEnvironmentFile` reads and writes `senvironment.xr`: no header, only chunks numbered from zero, one
`SoundEnvironment` preset each. A library read and written back is byte for byte the original.

A preset is a `u32` version, a name, and twelve reverb parameters. Version 4 adds the EAX room it was authored from
(`environment`), which the engine does not play. `normalize` turns a version 3 preset into the version 4 the engine
saves.

Levels refer to a preset by name, ignoring ASCII case, and compiled sound geometry by number. So names must be non-empty
and unique ignoring case, and removing a preset renumbers those after it.

## Errors

- A recognized comment that is truncated, holds a non-finite parameter, or has a maximum or maximum AI distance below
  0.1 fails the read with `XrfError::Invalid`.
- Environment reads fail on a preset of a version other than 3 or 4, one that does not fill its chunk, or a chunk the
  engine would never reach. The engine skips a preset older than 3 and reads a later one as 4.

## Checks

Run `cargo test --locked -p xray-sound` from the repository root.
