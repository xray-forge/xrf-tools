# xrf-audio-scene

The messages a host sends to describe a scene's sound, with no audio device, decoder or acoustics attached.

[xrf-world](../xrf-world/README.md) fills them as it schedules a level's sound; [xrf-audio](../xrf-audio/README.md)
plays them and re-exports these types. A crate that only schedules sound depends on this one and stays free of the
device and decoders, as does one that only keeps the volumes a host persists: `AudioVolumes`, each bus's from 0 to 1,
and the `AudioGains` the mixer takes from them.

## What a frame holds

An `AudioSceneFrame` describes one moment on the scene's clock:

| Field           | Holds                                                                      |
| --------------- | -------------------------------------------------------------------------- |
| `scene`, `time` | The host's id for the scene and the scene's clock                          |
| `profile`       | `AudioEngineProfile`: vanilla (32 voices at once) or extended (1024)          |
| `is_audible`    | Whether the scene is heard; one that is not fades out and plays on, silent |
| `is_room_heard` | Whether the mixer's one reverb follows its room; at most one scene at once |
| `listener`      | `AudioListener`: where the scene is heard from                             |
| `heard`         | Which buses are heard, indexed by `AudioBus::get_index`                    |
| `emitters`      | One `AudioSceneEmitter` per sound playing                                  |

## Send frames

The host builds frames on its own thread and sends them through an `AudioSceneProducer`. The audio control thread takes
them from the other end, the `AudioSceneConsumer`, and gives each back to be filled again, so a running scene allocates
nothing.

```rust
use xrf_audio_scene::{AudioSceneFrame, AudioSceneProducer};

let (mut producer, mut consumer) = AudioSceneProducer::open();

assert!(producer.send(Box::new(AudioSceneFrame::default())).is_ok());

let frame: Box<AudioSceneFrame> = consumer.take().expect("the frame came through");

consumer.give_back(frame);
assert!(producer.take_spent().is_some());
```

- `send` never waits: with four frames still untaken it hands the frame back, to fill again next time.
- Dropping the producer closes the scene and fades its voices out.

## Checks

Run `cargo test --locked -p xrf-audio-scene` from the repository root.
