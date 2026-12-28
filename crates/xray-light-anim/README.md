# xray-light-anim

Reads, writes, evaluates and edits light animation libraries (`lanims.xr` in the game): named colour animations that
lamps and other lights use to pulse or flicker.

## Read and write a library

```rust
use xray_chunk::ChunkWriter;
use xray_light_anim::{LightAnimFile, LightAnimItem, LightAnimKey};

fn main() -> xrf_error::XrfResult {
  let library = LightAnimFile {
    version: 1,
    items: vec![LightAnimItem {
      name: "koster_01".into(),
      fps: 15.0,
      frame_count: 30,
      keys: vec![
        LightAnimKey { frame: 0, color: 0xFF_FF8000 },
        LightAnimKey { frame: 15, color: 0xFF_802000 },
      ],
    }],
  };

  let mut writer = ChunkWriter::new();
  library.write(&mut writer)?;

  let restored = LightAnimFile::read_from_bytes(writer.buffer)?;
  let item = restored.find_item("koster_01").expect("the animation is in the library");
  let keys = item.to_loaded_keys(restored.is_bgr());

  assert_eq!(restored, library);
  assert_eq!(item.get_duration_seconds(), Some(2.0));
  assert_eq!((keys[0].get_red(), keys[0].get_green(), keys[0].get_blue()), (0xFF, 0x80, 0x00));

  Ok(())
}
```

- Read with `read_from_path`, `read_from_file`, `read_from_bytes` (for an archived entry), or `read_from_chunk`.
- `write` emits the library as top-level chunks in the writer's buffer.

## The data

| Type            | Engine              | Holds                                                  |
| --------------- | ------------------- | ------------------------------------------------------ |
| `LightAnimFile` | `ELightAnimLibrary` | A `u16` version (chunk 0) and the animations (chunk 1) |
| `LightAnimItem` | `CLAItem`           | Name, its own frames per second, frame count, and keys |
| `LightAnimKey`  | —                   | A signed frame and a stored `u32` colour               |

- As in `ELightAnimLibrary::Load`, a file with no version chunk reads as version 0, and one with no items chunk holds no
  animations.
- Animations are children numbered from zero, read up to the first missing number as the engine does. Each is a common
  chunk (1) and a keys chunk (2).
- Frames are signed, and every shipped library keys some before zero: `svet_01` at `-1`, a modpack's `koster_00_old` at
  `-2`.
- The engine keeps keys in a map. `to_loaded_keys(is_bgr)` returns them as it holds them after load: by frame, a frame
  listed twice keeping the colour read last.

A version 0 library stores red and blue swapped; the engine fixes them on load and saves version 1. The crate keeps the
stored colours and version:

- `is_bgr` reports such a library, and `to_loaded_keys(file.is_bgr())` gives the colours the engine uses.
- `LightAnimFile::normalize` converts the whole library to what `Load` holds and `Save` writes: version 1, RGB colours,
  keys by frame.

`get_alpha`, `get_red`, `get_green` and `get_blue` read a colour as the engine has it after load, high byte down.

## Evaluate an animation

```rust
use xray_light_anim::LightAnimItem;

let mut item = LightAnimItem::new("pulse");

item.resize(10).expect("ten frames");
item.insert_key(10, 0xFF_FFFFFF).expect("the last frame is keyed");

// Halfway from transparent black to opaque white, every channel floored as the engine does.
assert_eq!(item.interpolate_rgb(5), Some(0x7F_7F7F7F));
assert_eq!(item.calculate_rgb(0.5).map(|sample| sample.frame), Some(7));
assert_eq!(item.calculate_rgb(0.5).map(|sample| sample.color), item.interpolate_rgb(7));
assert_eq!(item.get_length_ms(), Some(666));
```

These port `CLAItem`'s own functions, in its `f32` arithmetic, over the keys as loaded:

| Method                                    | Engine                         | Returns                                                      |
| ----------------------------------------- | ------------------------------ | ------------------------------------------------------------ |
| `interpolate_rgb(frame)`                  | `InterpolateRGB`               | The colour at a frame                                        |
| `interpolate_bgr(frame)`                  | `InterpolateBGR`               | The same with red and blue exchanged, as lamps take it       |
| `calculate_rgb(seconds)`, `calculate_bgr` | `CalculateRGB`, `CalculateBGR` | The frame `floor((seconds mod length) * fps)` and its colour |
| `get_length_ms`                           | `Length_ms`                    | The `length()` of the script class `color_animator`          |

- Between two keys every channel, alpha included, is mixed linearly and floored back to a byte.
- Where the engine asserts or reads past its keys, these return `None`: a frame past the frame count, no keys, a frame
  before every key, or a rate that is not positive.
- They read colours as stored, so normalize a version 0 library first.

The renderer draws lights with its own `f32` copy of this; its tests keep it within one floor step of these results.

## Edit a library

The editing operations match the SDK editor (`TfrmEditLightAnim` over `CLAItem` and `ELightAnimLibrary`), and keep keys
as loaded.

- `LightAnimItem::new` starts an animation of 15 frames a second and one frame, with a transparent black key at frame 0.
  `resize` changes its frame count.
- `insert_key`, `delete_key` and `move_key` refuse a frame past the frame count, which the engine asserts on. The key at
  frame 0 cannot be deleted.
- `get_previous_key_frame` and `get_next_key_frame` step between keys like the editor's buttons.
- `append_item`, `clone_item`, `rename_item` and `remove_item` keep names unique, since the engine only finds the first
  animation with a name. `find_item_mut` edits one in place.

`write` keeps the library's version. Call `normalize` first to save as the engine does.

## Errors

Reads reject:

- a file that cannot be opened;
- an animation missing its common or keys chunk;
- a key count the keys chunk cannot hold, or bytes left over in it.

A library writes back byte for byte when it has a version chunk and numbers its animations from zero without a gap; the
writer always writes a version and renumbers from zero. Every `lanims.xr` in the reference trees (vanilla, CoC, CS,
Enhanced Edition, the extended tree, a modpack over it, Gunslinger) is version 1, numbered without a gap, with no frame
keyed twice.

## Checks

Run `cargo test --locked -p xray-light-anim` from the repository root.
