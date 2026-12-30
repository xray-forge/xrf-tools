use std::time::Duration;

use xrf_audio_scene::AudioSceneEmitter;
use xrf_engine_target::XrayEngine;

use crate::contract::sound::world_sound_kind::WorldSoundKind;
use crate::sound::emitters::sound_emitters::SoundEmitters;
use crate::sound::emitters::sound_play::SoundPlay;
use crate::sound::level::sound_clock::SoundClock;
use crate::sound::level::sound_time::SoundTime;
use crate::tests::sound::fixtures::{found, seconds};

fn playing(level: u64) -> SoundClock {
  SoundClock {
    level: seconds(level),
    behind: Duration::ZERO,
  }
}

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

// A sequence jumps the clock ahead and then back, but a sound moves only by the time played.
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

// A ten-second sequence of a level two seconds old: the sound's start falls before zero on the audio's clock.
#[test]
fn starts_a_sound_older_than_the_audios_clock_further_into_it() {
  let mut time: SoundTime = SoundTime::default();

  time.advance(playing(600));

  let mut placed: AudioSceneEmitter = start_at(time.get_now());

  time.advance(playing(610));
  time.resume(playing(2));
  time.place(&mut placed);

  // Eight of the ten seconds fall before zero, which is twelve seconds of the sound at its speed.
  assert_eq!((placed.start, placed.offset), (Duration::ZERO, seconds(12)));
}
