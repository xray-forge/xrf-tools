# xrf-audio-scene

Messages that describe a scene's sound to the audio runtime. The crate has no audio device, decoder or acoustics, so a
crate that only schedules sound or stores volumes can depend on it alone.

[xrf-world](../xrf-world/README.md) fills the messages as it schedules a level's sound, and
[xrf-audio](../xrf-audio/README.md) plays them and re-exports these types. `AudioVolumes` holds the volumes of
the master and each bus, from 0 to 1, for a host to store; the mixer takes `AudioGains` made from them.

## Contents of a frame

An `AudioSceneFrame` describes one moment on the scene's clock:

| Field           | Content                                                                         |
| --------------- | ------------------------------------------------------------------------------- |
| `scene`, `time` | The host's id for the scene and the scene's clock                               |
| `profile`       | `AudioEngineProfile`: vanilla (32 voices at once) or extended (1024)            |
| `is_audible`    | Whether the scene is audible; an inaudible one fades out and plays on, silent   |
| `is_room_heard` | Whether the mixer's one reverb follows this scene's room; at most one at a time |
| `listener`      | `AudioListener`: the position, orientation and velocity of the listener         |
| `heard`         | Audible buses, indexed by `AudioBus::get_index`                                 |
| `emitters`      | One `AudioSceneEmitter` per playing sound                                       |

## Send frames

The host builds frames on its own thread and sends them through an `AudioSceneProducer`. The audio control thread takes
them from the `AudioSceneConsumer` and gives each back to be filled again, so a running scene allocates nothing.

```rust
use xrf_audio_scene::{AudioSceneFrame, AudioSceneProducer};

let (mut producer, mut consumer) = AudioSceneProducer::open();

assert!(producer.send(Box::new(AudioSceneFrame::default())).is_ok());

let frame: Box<AudioSceneFrame> = consumer.take().expect("the frame came through");

consumer.give_back(frame);
assert!(producer.take_spent().is_some());
```

- `send` never waits: when four frames are still untaken, it returns the frame to be filled again.
- Dropping the producer closes the scene and fades its voices out.

## Checks

Run `cargo test --locked -p xrf-audio-scene` from the repository root.
