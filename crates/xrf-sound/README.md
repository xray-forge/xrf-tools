# xrf-sound

The sound files the engine plays, and the environment presets it mixes them in. It decodes through symphonia, and does
not play or encode sounds.

| Type                   | Does                                                                                    |
| ---------------------- | --------------------------------------------------------------------------------------- |
| `SoundFile`            | Reads an Ogg/Vorbis sound's headers, length and X-Ray parameters; writes new parameters |
| `VorbisDecoder`        | Decodes a sound's audio, seeking to the frame                                           |
| `WaveDecoder`          | Decodes an SDK source's PCM WAV the same way                                            |
| `SoundSource`          | Opens either by its container                                                           |
| `SoundEnvironmentFile` | Reads, edits and writes `senvironment.xr`, the reverb preset library                    |

## Read sound metadata

```rust,no_run
use xrf_sound::{SoundFile, SoundMetadata};

fn main() -> xrf_error::XrfResult {
  let sound = SoundFile::read_from_path("gamedata/sounds/weapons/shot.ogg")?;

  println!("{} channels at {} Hz for {:?}", sound.channels, sound.sample_rate, sound.get_duration());

  match sound.metadata {
    SoundMetadata::EngineDefaults => println!("Uses engine sound parameters"),
    SoundMetadata::XRay { version, parameters } => {
      println!("{version:?}: maximum distance {}", parameters.max_distance);
    }
  }

  Ok(())
}
```

### Validation depth

| Methods                                               | Work performed                                          |
| ----------------------------------------------------- | ------------------------------------------------------- |
| `read_from_path`, `read_from_bytes`                   | Read Vorbis headers, length and X-Ray metadata          |
| `read_parameters_from_head`                           | Read the X-Ray parameters from the sound's first 8 KB   |
| `read_strictly_from_path`, `read_strictly_from_bytes` | Also decode the audio stream to detect payload failures |

A header-only read proves that libvorbis would open the headers, not that the audio is valid:

- identification, comment and setup packets of one stream;
- Vorbis version 0, nonzero channels and sample rate;
- block sizes of 64 to 8192 samples, with framing bits set;
- every comment within its packet.

`samples_count` is `ov_pcm_total`, the granule position of the stream's last page, found from the end of the file
without reading the audio in between.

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
use xrf_sound::{SoundFile, XraySoundGameType};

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

## Decode a sound

`VorbisDecoder` decodes an in-memory Ogg/Vorbis sound packet by packet. It reads the Ogg pages itself, hands each audio
packet to symphonia's Vorbis codec, and places each packet's first frame as libvorbis does.

```rust,no_run
use xrf_sound::VorbisDecoder;

fn main() -> xrf_error::XrfResult {
  let bytes: Vec<u8> = xrf_fs::read("gamedata/sounds/music/outro.ogg")?;
  let mut decoder = VorbisDecoder::open(bytes.as_slice())?;
  let mut samples: Vec<f32> = Vec::new();

  decoder.seek(48_000)?;

  while let Some(first_frame) = decoder.decode_next(&mut samples)? {
    // A packet may start before the frame sought; drop what comes before it by `first_frame`.
    println!("{} frames from {first_frame}", samples.len() / usize::from(decoder.get_channels()));
  }

  Ok(())
}
```

- `seek` lands on the last page that places a frame at or before the target.
- Decoding stops at `get_samples_count`, trimming the last packet to it.
- A packet the codec refuses as corrupt is skipped; the packets after it wait for the next page's granule position.

`WaveDecoder` has the same methods for the PCM WAV (16-bit, 24-bit or float) the SDK keeps sources in. `SoundSource`
opens a sound as Ogg/Vorbis when `VorbisDecoder::is_ogg` recognizes it, and as WAV otherwise.

The `fixtures` feature exports `VorbisNoiseFixture`, an Ogg/Vorbis noise sound written without an encoder, with short
and long blocks, a packet over three pages and a trimmed last page.

## Sound environments

`SoundEnvironmentFile` reads and writes `senvironment.xr`: no header, only chunks numbered from zero, one
`SoundEnvironment` preset each. A library read and written back is byte for byte the original.

A preset is a `u32` version, a name, and twelve reverb parameters. Version 4 adds the EAX room it was authored from
(`environment`), which the engine does not play. `normalize` turns a version 3 preset into the version 4 the engine
saves.

Levels refer to a preset by name, ignoring ASCII case, and compiled sound geometry by number. So names must be non-empty
and unique ignoring case, and removing a preset renumbers those after it.

## Errors

- Sound reads and parameter writes wrap file, header, metadata and decoding failures in `XrfError::Invalid`, with source
  context.
- A recognized comment that is truncated, holds a non-finite parameter, or has a maximum or maximum AI distance below
  0.1 fails the read.
- Environment reads fail on a preset of a version other than 3 or 4, one that does not fill its chunk, or a chunk the
  engine would never reach. The engine skips a preset older than 3 and reads a later one as 4.

## Checks

Run `cargo test --locked -p xrf-sound` from the repository root.
