# xray-ppe

Reads, writes, evaluates and edits `.ppe` post-process effects, which the engine plays over the view
(`BasicPostProcessAnimator`, `CPostprocessAnimator`).

`PpeFile` holds an effect's animated colour and scalar parameters, plus, in version 2, a colour-grading texture and its
influence channel. Channels are [xray-animation-envelope](../xray-animation-envelope/README.md) envelopes. The crate
does not render effects or resolve texture names to assets.

## Read an effect

```rust,no_run
use xray_ppe::PpeFile;

fn main() -> xrf_error::XrfResult {
  let effect = PpeFile::read_from_path(&"gamedata/anims/psi.ppe")?;

  println!("version {}, {} keys", effect.get_version(), effect.get_keys_count());
  println!("{} seconds", effect.get_length_seconds());

  for value in effect.get_values() {
    println!("{}: {} keys", value.name, value.envelope.keys.len());
  }

  if let Some(color_map) = &effect.color_map {
    println!("Color-grading texture: {}", color_map.texture);
  }

  Ok(())
}
```

Use `read_from_bytes` for owned bytes (including archive entries), `read_from_file` for an open file, or `read` for a
reader at the effect's first byte.

## Parameters

The file is not a chunk tree: a `u32` version, then a fixed run of parameters. Nothing can be skipped, so a read either
accounts for every byte or fails.

`PpeFile` names each parameter after the engine's `pp_params`, in stored order:

| Field                                               | Contents                                                                                      |
| --------------------------------------------------- | --------------------------------------------------------------------------------------------- |
| `base_color`, `add_color`, `gray_color`             | A `PpeColor`: a `base` scalar the engine never reads, then red, green and blue envelopes each |
| `gray_value`, `blur`                                | One envelope each                                                                             |
| `duality_horizontal`, `duality_vertical`            | One envelope each                                                                             |
| `noise_intensity`, `noise_granularity`, `noise_fps` | One envelope each                                                                             |
| `color_map`                                         | Version 2 only: the influence envelope and gradient texture, whose name may be empty          |

- Version 2 only adds the colour map, so `get_version` follows from `color_map` and is not stored separately.
- `get_colors`, `get_values` and `get_channels` give the parameters under the names authors know them by, such as
  `base color red`.
- `get_length_seconds` is the longest first-to-last-key span, or zero: an effect with keys at 0.5 s and 5.5 s lasts 5 s.
- `PpeColor::get_keys_count` counts all three channels, where the engine counts red alone.

### Stricter than the engine

`BasicPostProcessAnimator::Load` checks neither the version nor the end of the file: it reads any version below 2 as 1,
any other as 2, and ignores bytes after the colour map. This crate refuses both, since writing such a file back would
change its version or drop its tail.

No shipped effect has either problem. Every effect of vanilla, Clear Sky, CoC, SGM, the extended tree and a modpack over
it reads, except their `fade_in_out.ppe` (played by the extended tree's companion script). That file is a version 1 body
under a version 2 header, so the engine reads its colour map from whatever memory follows; reading here fails, naming
the missing colour map.

## Play an effect

`evaluate(time)` returns the `PpeScreen` `time` seconds in, at full strength: the engine's `SPPInfo` as
`CPostprocessAnimator::Process` fills it.

- The file's colours are offsets added to `PpeScreen::IDENTITY` (`pp_identity`: base 0.5, gray 0.333, add 0).
- A noise parameter with no keys keeps the identity's value: intensity 0, granularity 1, fps 30.
- A keyed noise fps plays at a hundred times its stored value.

`lerp(factor)` fades that screen from the identity as an effector's factor does in `SPPInfo::lerp`. Noise is copied at
full strength, so the engine stops on a noise granularity at or below zero at any factor;
`find_refused_noise_granularity` finds the first time an effect reaches one.

`get_played_time(elapsed, playback)` is the effect time `elapsed` after it starts, counted from zero, not from the first
key. Past `get_length_seconds`, a cyclic effect (`AnimationPlayback::Looped`) starts again by whole lengths, and one
played once (`AnimationPlayback::Once`) runs on until its effector ends.

```rust
use std::time::Duration;

use xray_animation_envelope::{AnimationEnvelope, AnimationKey, AnimationPlayback, AnimationShape};
use xray_ppe::{PpeFile, PpeScreen};

let blur = |value: f32, time: f32| AnimationKey { value, time, shape: AnimationShape::Linear, ..Default::default() };
let effect = PpeFile {
  blur: AnimationEnvelope { keys: vec![blur(0.0, 0.0), blur(1.0, 2.0)], ..Default::default() },
  ..PpeFile::default()
};
let time = effect.get_played_time(Duration::from_secs(3), AnimationPlayback::Looped);
let screen: PpeScreen = effect.evaluate(time);

assert_eq!(time, 1.0);
assert_eq!(screen.blur, 0.5);
assert_eq!(screen.base_color, PpeScreen::IDENTITY.base_color);
```

## Edit an effect

`insert_key`, `delete_key`, `get_key_times` and `get_envelope_mut` mirror the SDK's post-process editor
(`CPostProcessParam`). They take a `PpeParameter`, one of the eleven in the engine's order, and a `PpeColorChannel`
where a colour's channel matters.

- `insert_key` clears the key's tension, continuity and bias.
- `delete_key` removes a key from every channel of a colour, and `get_key_times` lists a colour's keys by its red
  channel.
- Editing the influence of a version 1 effect gives it a colour map, making it version 2.

## Write an effect

`PpeFile::write` produces the complete file in `writer.buffer`, with no chunk header:

```rust
use xray_chunk::ChunkWriter;
use xray_ppe::PpeFile;

fn main() -> xrf_error::XrfResult {
  let effect = PpeFile::default();

  let mut writer = ChunkWriter::new();
  effect.write(&mut writer)?;
  let restored = PpeFile::read_from_bytes(writer.buffer)?;

  assert_eq!(restored, effect);
  assert_eq!(restored.get_version(), PpeFile::FIRST_VERSION);

  Ok(())
}
```

- The version written is the one the colour map implies. The engine's own save raises every effect to version 2, but
  most shipped effects are version 1.
- A supported effect read and written back is byte for byte the file it came from.
- Envelopes are written as the envelope crate's [encoding](../xray-animation-envelope/README.md#encoding) describes, and
  its encoding errors are returned.

## Checks

Run `cargo test --locked -p xray-ppe` from the repository root.
