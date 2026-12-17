use std::time::Duration;

use xrf_audio_scene::AudioSceneEmitter;
use xrf_engine_target::XrayEngine;

use crate::contract::sound::world_sound_kind::WorldSoundKind;
use crate::sound::emitters::sound_emitters::SoundEmitters;
use crate::sound::emitters::sound_play::SoundPlay;
use crate::sound::level::sound_clock::SoundClock;
use crate::sound::level::sound_time::SoundTime;
use crate::tests::sound::{found, seconds};

fn playing(level: u64) -> SoundClock {
  SoundClock {
    level: seconds(level),
    behind: Duration::ZERO,
  }
}

/// An emitter started at `start`, of a sound at one and a half times its speed.
fn start_at(start: Duration) -> AudioSceneEmitter {
  let mut emitters: SoundEmitters = SoundEmitters::default();
  let mut filled: Vec<AudioSceneEmitter> = Vec::new();

  emitters.play(
    XrayEngine::Vanilla,
    SoundPlay {
      frequency: 1.5,
      ..SoundPlay::new(&found("music\\a", 60), WorldSoundKind::Music, [0.0; 3], start)
    },
  );
  emitters.fill(&mut filled, start);
  filled.remove(0)
}

// Neither a sequence's jump ahead nor the clock handed back behind it moves where a sound stands on the audio's clock
// by anything but the time played.
#[test]
fn goes_on_from_where_it_stands_as_a_sequence_hands_the_clock_back() {
  let mut time: SoundTime = SoundTime::default();

  time.advance(playing(20));
  time.advance(playing(600));

  let started: AudioSceneEmitter = start_at(time.get_now());

  time.advance(playing(604));
  time.resume(playing(21));
  assert_eq!(time.get_step(), Duration::ZERO);
  time.advance(playing(22));
  assert_eq!(time.get_step(), seconds(1));

  let mut placed: AudioSceneEmitter = started;

  time.place(&mut placed);
  assert_eq!(time.get_audio(), seconds(22));
  assert_eq!((placed.start, placed.offset), (seconds(17), Duration::ZERO));
}

// A sequence of ten seconds over a level two seconds old: the audio's clock has no time as early as the sound started,
// so it is told of it further in.
#[test]
fn starts_a_sound_older_than_the_audios_clock_further_into_it() {
  let mut time: SoundTime = SoundTime::default();

  time.advance(playing(600));

  let mut placed: AudioSceneEmitter = start_at(time.get_now());

  time.advance(playing(610));
  time.resume(playing(2));
  time.place(&mut placed);

  // Eight of its ten seconds fall before the clock's nought, twelve of the sound's at its speed.
  assert_eq!((placed.start, placed.offset), (Duration::ZERO, seconds(12)));
}
