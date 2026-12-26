use std::time::Duration;

use xrf_engine_target::XrayEngine;

use crate::contract::sound::report::world_sound_music_report::WorldSoundMusicReport;
use crate::contract::sound::world_music_command::WorldMusicCommand;
use crate::contract::sound::world_sound_kind::WorldSoundKind;
use crate::host::sound::level::world_music_track::WorldMusicTrack;
use crate::sound::emitters::live_emitter::LiveEmitter;
use crate::sound::emitters::sound_emitters::SoundEmitters;
use crate::sound::emitters::sound_play::SoundPlay;
use crate::sound::sound_random::SoundRandom;

/// Seed of the music's picks and pauses, the same on every level open.
const SEED: u64 = 0x0B5E_55ED;

/// Wait before picking again when no track is eligible.
const RECHECK: Duration = Duration::from_secs(10);

/// Positions, relative to the listener, of a track's halves, which the vanilla engine plays without a stereo file.
const HALF_POSITIONS: [[f32; 3]; 2] = [[-0.5, 0.0, 0.3], [0.5, 0.0, 0.3]];

/// Music of a level as `CLevelSoundManager::Update` plays it, with the viewer's `WorldMusicCommand`s on top.
///
/// When no track plays and a check is due, it picks a track eligible at the game's hour and plays it 2D, or checks
/// again after ten seconds. A random pause follows each track.
///
/// The vanilla engine picks at random among the eligible tracks. The extended engine shuffles all tracks once and takes
/// the first eligible one not yet played, reshuffling when none is left.
pub(crate) struct LevelMusic {
  tracks: Vec<WorldMusicTrack>,
  engine: XrayEngine,
  /// Playing track, if any.
  current: Option<PlayingTrack>,
  /// Index in `tracks` of the track chosen by hand; `None` while the schedule picks.
  chosen: Option<usize>,
  next: Duration,
  /// Tracks the extended engine has played since the last shuffle.
  played: Vec<usize>,
  random: SoundRandom,
}

/// Playing track: its index in the music's tracks, and its emitters.
struct PlayingTrack {
  index: usize,
  emitters: Vec<u64>,
}

impl LevelMusic {
  pub(crate) fn new(mut tracks: Vec<WorldMusicTrack>, engine: XrayEngine) -> Self {
    let mut random: SoundRandom = SoundRandom::new(SEED);

    if engine == XrayEngine::Extended {
      Self::shuffle(&mut tracks, &mut random);
    }

    Self {
      tracks,
      engine,
      current: None,
      chosen: None,
      next: Duration::ZERO,
      played: Vec::new(),
      random,
    }
  }

  /// Advances the music to `now` in the sound's time; `game_time` is the time of day in milliseconds.
  pub(crate) fn update(&mut self, emitters: &mut SoundEmitters, game_time: u32, now: Duration) {
    if self.tracks.is_empty() {
      return;
    }

    if self.current.is_none() {
      if let Some(index) = self.chosen {
        self.current = Some(self.play(emitters, index, now, Duration::ZERO));
      } else if now > self.next {
        self.pick(emitters, game_time, now);
      }
    }

    if let Some(current) = &self.current
      && !Self::is_track_playing(emitters, &current.emitters, now)
    {
      let pause: [u32; 2] = self.tracks[current.index].pause;

      self.current = None;
      self.next = now;

      if pause != [0, 0] && self.chosen.is_none() {
        self.next += self.random.millis(pause);
      }
    }
  }

  /// Applies a command at `now` in the sound's time, and returns whether it could.
  ///
  /// It cannot play a track the level lacks, or seek while no track plays.
  pub(crate) fn command(&mut self, emitters: &mut SoundEmitters, command: &WorldMusicCommand, now: Duration) -> bool {
    match command {
      WorldMusicCommand::Schedule => {
        if self.chosen.take().is_some() {
          self.stop(emitters);
          self.next = now;
        }

        true
      }
      WorldMusicCommand::Play { track } => {
        let Some(index) = self.tracks.iter().position(|it| it.name == *track) else {
          return false;
        };

        self.stop(emitters);
        self.chosen = Some(index);
        self.current = Some(self.play(emitters, index, now, Duration::ZERO));

        true
      }
      WorldMusicCommand::Seek { position } => {
        let Some(index) = self.current.as_ref().map(|current| current.index) else {
          return false;
        };
        let length: Duration = self.get_length(index);
        let offset: Duration = Duration::from_millis(*position).min(length);

        self.stop(emitters);
        self.current = Some(self.play(emitters, index, now, offset));

        true
      }
    }
  }

  /// Reports the playing track with its progress, or the wait until the next pick, and the names of every track.
  pub(crate) fn report(&self, emitters: &SoundEmitters, now: Duration) -> WorldSoundMusicReport {
    let heard: Option<&LiveEmitter> = self.current.as_ref().and_then(|current| {
      emitters
        .iter_playing(now)
        .find(|live| current.emitters.contains(&live.emitter.id))
    });
    let index: Option<usize> = heard.and(self.current.as_ref()).map(|current| current.index);
    let mut tracks: Vec<String> = self.tracks.iter().map(|track| track.name.clone()).collect();

    tracks.sort();

    WorldSoundMusicReport {
      wait: if heard.is_some() {
        Duration::ZERO
      } else {
        self.next.saturating_sub(now)
      },
      position: heard.map_or(Duration::ZERO, |live| {
        now.saturating_sub(live.emitter.start) + live.emitter.offset
      }),
      length: index.map_or(Duration::ZERO, |index| self.get_length(index)),
      track: index.map(|index| self.tracks[index].name.clone()),
      chosen: self.chosen.map(|index| self.tracks[index].name.clone()),
      tracks,
    }
  }

  /// Returns the name of the track chosen by hand, if any.
  pub(crate) fn get_chosen(&self) -> Option<&str> {
    self.chosen.map(|index| self.tracks[index].name.as_str())
  }

  pub(crate) fn iter_tracks(&self) -> impl Iterator<Item = &WorldMusicTrack> {
    self.tracks.iter()
  }

  fn pick(&mut self, emitters: &mut SoundEmitters, game_time: u32, now: Duration) {
    let eligible: Vec<usize> = (0..self.tracks.len())
      .filter(|index| Self::is_eligible(self.tracks[*index].hours, game_time))
      .filter(|index| self.engine == XrayEngine::Vanilla || !self.played.contains(index))
      .collect();
    let picked: Option<usize> = match self.engine {
      XrayEngine::Vanilla => (!eligible.is_empty()).then(|| eligible[self.random.index(eligible.len())]),
      XrayEngine::Extended => eligible.first().copied(),
    };

    let Some(index) = picked else {
      if self.engine == XrayEngine::Extended {
        self.played.clear();
        Self::shuffle(&mut self.tracks, &mut self.random);
      }

      self.next = now + RECHECK;

      return;
    };

    self.played.push(index);
    self.current = Some(self.play(emitters, index, now, Duration::ZERO));
  }

  /// Stops the playing track at once.
  fn stop(&mut self, emitters: &mut SoundEmitters) {
    for id in self.current.take().into_iter().flat_map(|current| current.emitters) {
      emitters.stop(id);
    }
  }

  /// Returns the length of a track: that of its stereo file, or of its halves when only they play.
  fn get_length(&self, index: usize) -> Duration {
    let track: &WorldMusicTrack = &self.tracks[index];

    track
      .stereo
      .info
      .or_else(|| track.halves.as_ref().and_then(|[left, _]| left.info))
      .map_or(Duration::ZERO, |info| info.length)
  }

  /// Plays a track from `offset` at its volume (`SMusicTrack::Play`): the stereo file in 2D, or the vanilla engine's
  /// halves to either side.
  fn play(&self, emitters: &mut SoundEmitters, index: usize, now: Duration, offset: Duration) -> PlayingTrack {
    let track: &WorldMusicTrack = &self.tracks[index];
    let play = |sound, position| SoundPlay {
      is_2d: true,
      volume: track.volume,
      offset,
      ..SoundPlay::new(sound, WorldSoundKind::Music, position, now)
    };
    let playing: Vec<u64> = if track.stereo.info.is_some() {
      emitters
        .play(self.engine, play(&track.stereo, [0.0; 3]))
        .into_iter()
        .collect()
    } else {
      match (&track.halves, self.engine) {
        (Some(halves), XrayEngine::Vanilla) => halves
          .iter()
          .zip(HALF_POSITIONS)
          .filter_map(|(half, position)| emitters.play(self.engine, play(half, position)))
          .collect(),
        _ => Vec::new(),
      }
    };

    PlayingTrack {
      index,
      emitters: playing,
    }
  }

  /// Returns whether the stereo file or both halves still play (`SMusicTrack::IsPlaying`).
  fn is_track_playing(emitters: &SoundEmitters, playing: &[u64], now: Duration) -> bool {
    !playing.is_empty() && playing.iter().all(|id| emitters.is_playing(*id, now))
  }

  /// Returns whether `game_time` is within a track's hours, which may cross midnight (`SMusicTrack::in`).
  ///
  /// A track from hour zero to any other is always eligible.
  fn is_eligible([from, to]: [u32; 2], game_time: u32) -> bool {
    if from == 0 && to != 0 {
      return true;
    }

    if to < from {
      game_time >= from || game_time <= to
    } else {
      game_time >= from && game_time < to
    }
  }

  /// Shuffles the tracks by Fisher-Yates over the schedule's own random numbers, `std::shuffle`.
  fn shuffle(tracks: &mut [WorldMusicTrack], random: &mut SoundRandom) {
    for last in (1..tracks.len()).rev() {
      tracks.swap(last, random.index(last + 1));
    }
  }
}
