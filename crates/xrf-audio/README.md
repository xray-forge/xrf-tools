# xrf-audio

Plays sound for the XRF tools: a mixer of preallocated voices on the audio thread, the control side that steers it,
decoding and streaming of the game's sounds, and the output device. It depends on neither Tauri nor the VFS. The caller
passes sounds as bytes, so an editor, a CLI or a game can use it.

## Play a sound

`AudioEngineParts::new` makes the two halves. The `AudioEngine` stays with the caller; the `AudioMixer` goes to an
`AudioOutput`, which plays it on a device, or to an `OfflineRender`, which renders it without one.

```rust,no_run
use std::sync::Arc;

use xrf_audio::{
  AudioBus, AudioEngineParts, AudioEngineSettings, AudioOutput, AudioOutputChoice, AudioPlay, DecodedSound,
  SoundDecoder, SoundStream, SoundStreamStart, VoiceSource,
};

fn main() -> xrf_error::XrfResult {
  let AudioEngineParts { mut engine, mixer } = AudioEngineParts::new(AudioEngineSettings::default());
  let _output = AudioOutput::start(mixer, AudioOutputChoice::SystemDefault)?;

  // A short sound, decoded once and shared by every voice that plays it.
  let shot: Arc<[u8]> = xrf_fs::read("gamedata/sounds/weapons/shot.ogg")?.into();
  let sound = Arc::new(DecodedSound::decode(shot)?);
  let source = VoiceSource::Decoded { sound, start_frame: 0, is_looped: false };

  engine.play(AudioPlay::new(source, AudioBus::World)).expect("a voice is free");

  // A long one, decoded on a thread of its own as it plays.
  let music: Arc<[u8]> = xrf_fs::read("gamedata/sounds/music/credits.ogg")?.into();
  let format = SoundDecoder::open(music.clone())?.get_format();
  let reader = SoundStream::start(music, format, SoundStreamStart { frame: 0, is_looped: true })?;
  let voice = engine.play(AudioPlay::new(VoiceSource::Streamed(reader), AudioBus::Music)).expect("a voice is free");

  engine.set_bus_gain(AudioBus::Music, 0.5).expect("the audio thread takes commands");
  println!("{:?}", engine.get_playback(voice));

  Ok(())
}
```

`AudioEngine::play` returns an `AudioVoiceId` for `stop`, `pause`, `resume`, `set_voice_gain`, `set_voice_rate` and
`get_playback`. A call with the id of a voice whose slot has since played another sound is ignored.

## Pick a layer

| Need                                                 | Use                                                     |
| ---------------------------------------------------- | ------------------------------------------------------- |
| Play voices from your own control loop               | `AudioEngine` with an `AudioOutput`                     |
| Render the mixer without a device                    | `OfflineRender`                                         |
| Render a whole scene repeatably, without a device    | `OfflineSession`                                        |
| Media-player controls for one sound                  | `AudioTransport`                                        |
| Steer audio from any thread and receive state events | `AudioServer`, which owns the engine and its transports |
| Play a level's emitters with placement and acoustics | `AudioServer::open_scene`                               |

## The audio thread

`AudioMixer::render` takes no lock and allocates nothing. The control side allocates each voice, and the mixer moves it
into a preallocated slot. A finished voice returns through a ring and is freed on the engine's next call, or by
`AudioEngine::collect`.

The control side reaches the audio thread in two ways:

| Way                    | Carries                                                | When it is full                                 |
| ---------------------- | ------------------------------------------------------ | ----------------------------------------------- |
| Command ring           | A voice's start, pause, resume, stop; bus and master   | Refused with `AudioError::CommandsFull`         |
| Slot's parameter block | Gain, rate, pan, and a spatial voice's acoustics block | Never: the latest write wins, read once a block |

A full voice pool refuses a voice with `AudioError::VoicesExhausted`.

- The mixer renders in blocks of `AudioMixer::BLOCK_FRAMES` frames and takes commands and parameters before each one, so
  a command waits at most one block, whatever the device's buffer.
- `AudioPlay::at` sets the mixer frame at which a voice starts. If that frame has passed, the voice starts as far into
  the sound as it would have reached.
- Gains move over 10 ms, and a pause, resume or stop fades over 5 ms, so nothing clicks.
- The four buses (`Music`, `Ambience`, `World`, `Previews`) are scaled and summed under the master, whose peak limiter
  keeps the output within full scale.
- A device with more than two channels gets silence past the first two; a mono device gets the average of the two.
- `AudioMixerMeter` (`AudioEngine::get_meter`) reads the mixer's clock, load, overruns and held voices.

`AudioServer::open_tap` gives a recorder the mix before the master, so the editor's volume stays out of the recording.
A block that the reader has no room for is dropped and counted. The stream ends with `AudioTapEnd::RateChanged` when a
device opens at another rate. `AudioMixerMeter::get_anchor` gives the playback time of a frame, to align the sound with
the picture.

## Sounds

`SoundDecoder` reads three formats through [xrf-sound](../xrf-sound/README.md)'s `SoundSource`:

- Ogg/Vorbis, as the game ships sounds.
- PCM WAV (16-bit, 24-bit or float) and FLAC, as sounds are authored.

Only one or two channels are accepted, as in the game engines. A sound's length is the engine's count (`ov_pcm_total`)
for Ogg/Vorbis and the track's stated length for WAV and FLAC, but decoding gives every frame in the container. Seeking
is exact to the frame.

A sound is held in one of three ways:

- `DecodedSound` holds it whole, interleaved at its own rate, for short sounds.
- `SoundStream` decodes a long one on its own thread, about 0.7 s ahead of the voice. The voice plays silence until the
  first frames arrive, and ends when the sound cannot be opened or sought, or does not match its `SoundFormat`;
  `StreamControl::get_failure` gives the reason.
- `SoundPeaks::read` reduces it to the loudest sample of each stretch, for a waveform, without holding it.

## The device

`AudioOutput` plays the mixer over cpal from its own thread, at the device's default rate and channels.
`AudioDevices::list` returns the names of the system's output devices.

- It uses the system default, or the device in `AudioOutputChoice::Device` while that one is present. When the device
  goes, a new stream opens with the same mixer and voices.
- Without a device it renders the mixer at a device's pace and drops the result, so commands are taken and voices play
  out. It retries a device every 2 s; `AudioOutput::get_status` gives the reason none plays.
- When a closed stream's device still holds the mixer, voices and clock stand still, and no device is tried until the
  mixer comes back.
- On macOS it does not list devices during playback and relies on the stream's own rerouting and loss errors.

## The control thread

`AudioServer::start` makes the engine, starts its `AudioOutput`, and starts the thread `xrf-audio-control`, which owns
the `AudioEngine`, every `AudioTransport` and every scene. Clones of the server are handles to that thread, usable from
any thread.

- `open_transport` probes the sound on the caller's thread, then passes the transport to the control thread.
- `steer_transport` (an `AudioTransportCommand`) and `describe_transport` wait for the thread's reply, two seconds at
  most. `set_gains` and `close_transport` return at once.
- Every 10 ms the thread frees finished voices and sends each transport's changed state to the host's `AudioEventSink`.
  Playback, looping and failures are sent at once, the position every `AudioServer::POSITION_INTERVAL` while playing.
- `AudioServer::start_on` runs a server over an engine whose mixer the caller renders. `shut_down` closes the
  transports and scenes and ends the thread.

The sink must hold no server handle, or the thread would keep itself alive.

## Scenes and acoustics

`AudioServer::open_scene` opens a level's sound on the control thread. The host sends `AudioSceneFrame`s (the playing
emitters, the listener and the clock) through the returned `AudioSceneProducer`, without waiting. These types come from
[xrf-audio-scene](../xrf-audio-scene/README.md) and are re-exported here.

The thread plays the loudest emitters by priority, up to the engine's voice targets. Each starts on the mixer frame that
the scene's clock gives it.

With the `steam-audio` feature, `AudioAcoustics::load_installed` loads Steam Audio from the install. A spatial mono
voice then gets distance, air absorption, occlusion by the walls of `AudioSceneGeometry`, binaural rendering and the
listener's reverb. Walls do not muffle an emitter whose `is_occluded` is false. Without the feature, or when the library
does not load, sound plays dry with one distance curve and panning.

`OfflineSession` runs all of this without a device or a thread, on a clock of the frames it renders, so the same frames
give the same result. `with_stepped_acoustics` also runs the acoustics simulation inline on that clock.

## Known limitation

When a device opens at another rate, playing spatial voices get new effects for it. A spatial voice created at the old
rate that reaches the mixer only after the change keeps the old rate's effects until it starts over, as does a playing
one whose new effects cannot be made.

## Checks

Run `cargo test --locked -p xrf-audio` from the repository root. The device test opens the machine's real default
device, or reports that there is none.
