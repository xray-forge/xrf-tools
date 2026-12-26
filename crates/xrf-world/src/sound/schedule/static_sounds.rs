use std::time::Duration;

use xrf_engine_target::XrayEngine;

use crate::contract::sound::world_sound_kind::WorldSoundKind;
use crate::host::sound::level::world_static_sound::WorldStaticSound;
use crate::sound::emitters::sound_emitters::SoundEmitters;
use crate::sound::emitters::sound_play::SoundPlay;
use crate::sound::sound_random::SoundRandom;

/// Seed of the static sounds' schedule, the same on every level open.
const SEED: u64 = 0x57A7_1C50;

/// Static sounds of a level, played each frame as in `SStaticSound::Update` by the windows of `WorldStaticSound`.
///
/// A sound past its stop time or outside its active window gets a deferred stop.
pub(crate) struct StaticSounds {
  sounds: Vec<StaticSound>,
  random: SoundRandom,
}

struct StaticSound {
  record: WorldStaticSound,
  emitter: Option<u64>,
  /// `m_NextTime` and `m_StopTime` in the sound's time; without a stop time the sound plays forever.
  next: Duration,
  stop: Option<Duration>,
}

impl StaticSounds {
  pub(crate) fn new(records: Vec<WorldStaticSound>) -> Self {
    Self {
      sounds: records
        .into_iter()
        .map(|record| StaticSound {
          record,
          emitter: None,
          next: Duration::ZERO,
          stop: None,
        })
        .collect(),
      random: SoundRandom::new(SEED),
    }
  }

  /// Iterates the records in the level's order.
  pub(crate) fn iter_records(&self) -> impl Iterator<Item = &WorldStaticSound> {
    self.sounds.iter().map(|sound| &sound.record)
  }

  /// Advances every sound to `now` in the sound's time; `game_time` is the time of day in milliseconds.
  pub(crate) fn update(&mut self, emitters: &mut SoundEmitters, engine: XrayEngine, game_time: u32, now: Duration) {
    for sound in &mut self.sounds {
      let record: &WorldStaticSound = &sound.record;
      let is_playing: bool = sound.emitter.is_some_and(|id| emitters.is_playing(id, now));

      if !Self::is_active(record.active, game_time) {
        if is_playing && let Some(id) = sound.emitter {
          emitters.stop_deferred(id, now);
        }

        continue;
      }

      if is_playing {
        if let (Some(id), Some(stop)) = (sound.emitter, sound.stop)
          && now >= stop
        {
          emitters.stop_deferred(id, now);
        }

        continue;
      }

      let play = |is_looped: bool| SoundPlay {
        is_looped,
        object: record.object,
        volume: record.volume,
        frequency: record.frequency,
        ..SoundPlay::new(&record.sound, WorldSoundKind::Static, record.position, now)
      };

      if record.pause == [0, 0] {
        sound.emitter = emitters.play(engine, play(true));
        sound.stop = None;
      } else if now >= sound.next {
        let is_full_play: bool = record.play == [0, 0];

        sound.emitter = emitters.play(engine, play(!is_full_play));

        if is_full_play {
          // Length of the file in whole milliseconds, whatever its playing speed.
          let length: Duration = record.sound.info.map_or(Duration::ZERO, |info| {
            Duration::from_millis(info.length.as_millis() as u64)
          });

          sound.stop = None;
          sound.next = now + length + self.random.millis(record.pause);
        } else {
          let stop: Duration = now + self.random.millis(record.play);

          sound.stop = Some(stop);
          sound.next = stop + self.random.millis(record.pause);
        }
      }
    }
  }

  /// Returns whether `game_time` is in the window `[from, to)`; both zero means always.
  fn is_active([from, to]: [u32; 2], game_time: u32) -> bool {
    (from == 0 && to == 0) || (game_time >= from && game_time < to)
  }
}
