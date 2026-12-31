use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use xrf_audio_scene::AudioSceneEmitter;
use xrf_engine_target::XrayEngine;

use crate::contract::sound::world_sound_kind::WorldSoundKind;
use crate::host::sound::world_sound_info::WorldSoundInfo;
use crate::sound::emitters::live_emitter::LiveEmitter;
use crate::sound::emitters::sound_play::SoundPlay;

/// Next emitter id, unique across all scenes and their restarts, so the audio never takes a new play for an old one.
static NEXT_EMITTER: AtomicU64 = AtomicU64::new(1);

/// Fade of a deferred stop: the engine's `fade_volume` falls from one by ten per second (`update_culling`).
const STOP_FADE: Duration = Duration::from_millis(100);

/// Sounds a scene has started that have not ended in the sound's time (`SoundTime`, `_feedback()`).
#[derive(Default)]
pub(crate) struct SoundEmitters {
  /// Playing sounds in ascending order of ids, which the per-frame lookups binary search.
  live: Vec<LiveEmitter>,
}

impl SoundEmitters {
  /// Starts a sound and returns its emitter; `None` for a missing file, which plays nothing.
  pub(crate) fn play(&mut self, engine: XrayEngine, play: SoundPlay<'_>) -> Option<u64> {
    let info: WorldSoundInfo = play.sound.info?;
    let id: u64 = NEXT_EMITTER.fetch_add(1, Ordering::Relaxed);
    // A stereo file always plays 2D, from the listener (`set_position`, `switch_to_2D`).
    let is_2d: bool = play.is_2d || info.is_stereo;
    let position: [f32; 3] = if info.is_stereo { [0.0; 3] } else { play.position };
    let frequency: f32 = if play.frequency.is_finite() && play.frequency > 0.0 {
      play.frequency
    } else {
      1.0
    };
    let [min_distance, max_distance] = play.range.unwrap_or([info.min_distance, info.max_distance]);

    self.live.push(LiveEmitter {
      emitter: AudioSceneEmitter {
        id,
        sound: Arc::clone(&play.sound.reference),
        bus: play.kind.get_category().get_bus(),
        position,
        velocity: [0.0; 3],
        start: play.start,
        offset: play.offset,
        stop: None,
        is_looped: play.is_looped,
        is_2d,
        volume: play.volume,
        frequency,
        min_distance,
        max_distance,
        base_volume: info.base_volume,
        is_occluded: info.is_occluded,
        // The extended engine plays its music with `sm_Intro`, which sends nothing to the reverb.
        has_reverb: !(play.kind == WorldSoundKind::Music && engine == XrayEngine::Extended),
      },
      kind: play.kind,
      object: play.object,
      // `fTimeToStop`: the rest of the file at the sound's speed. A very slow sound can outlast any clock, and then
      // never ends.
      end: (!play.is_looped).then(|| {
        let left: f64 = info.length.saturating_sub(play.offset).as_secs_f64() / f64::from(frequency);

        Duration::try_from_secs_f64(left).map_or(Duration::MAX, |left| play.start.saturating_add(left))
      }),
      is_new: true,
    });

    Some(id)
  }

  /// Returns whether the emitter still plays at `now` (`_feedback()`): neither played out nor faded out after a stop.
  pub(crate) fn is_playing(&self, id: u64, now: Duration) -> bool {
    self.find(id).is_some_and(|live| Self::is_alive(live, now))
  }

  /// Fades the emitter out from `now` (`stop_deferred`); one already stopping keeps its fade.
  pub(crate) fn stop_deferred(&mut self, id: u64, now: Duration) {
    if let Some(live) = self.find_mut(id)
      && live.emitter.stop.is_none()
    {
      live.emitter.stop = Some(now);
    }
  }

  /// Ends the emitter at once (`stop`).
  pub(crate) fn stop(&mut self, id: u64) {
    if let Ok(index) = self.live.binary_search_by_key(&id, |live| live.emitter.id) {
      self.live.remove(index);
    }
  }

  pub(crate) fn set_volume(&mut self, id: u64, volume: f32) {
    if let Some(live) = self.find_mut(id) {
      live.emitter.volume = volume;
    }
  }

  /// Moves a spatial sound to `position` in engine space with `velocity` (`set_position`); a 2D sound stays at the
  /// listener.
  pub(crate) fn set_position(&mut self, id: u64, position: [f32; 3], velocity: [f32; 3]) {
    if let Some(live) = self.find_mut(id)
      && !live.emitter.is_2d
    {
      live.emitter.position = position;
      live.emitter.velocity = velocity;
    }
  }

  /// Drops the sounds that no longer play at `now`, except those no frame has carried yet.
  pub(crate) fn retire(&mut self, now: Duration) {
    self.live.retain(|live| live.is_new || Self::is_alive(live, now));
  }

  /// Adds every emitter of a frame at `now` to `out` and marks it carried.
  ///
  /// It includes sounds started since the last frame, however short.
  pub(crate) fn fill(&mut self, out: &mut Vec<AudioSceneEmitter>, now: Duration) {
    for live in &mut self.live {
      if live.is_new || Self::is_alive(live, now) {
        out.push(live.emitter.clone());
      }

      live.is_new = false;
    }
  }

  /// Iterates the sounds playing at `now`.
  pub(crate) fn iter_playing(&self, now: Duration) -> impl Iterator<Item = &LiveEmitter> {
    self.live.iter().filter(move |live| Self::is_alive(live, now))
  }

  /// A delayed sound counts from its start, since the engine's emitter holds the sound while it waits.
  fn is_alive(live: &LiveEmitter, now: Duration) -> bool {
    live.end.is_none_or(|end| now < end) && live.emitter.stop.is_none_or(|stop| now < stop + STOP_FADE)
  }

  fn find(&self, id: u64) -> Option<&LiveEmitter> {
    let index: usize = self.live.binary_search_by_key(&id, |live| live.emitter.id).ok()?;

    self.live.get(index)
  }

  fn find_mut(&mut self, id: u64) -> Option<&mut LiveEmitter> {
    let index: usize = self.live.binary_search_by_key(&id, |live| live.emitter.id).ok()?;

    self.live.get_mut(index)
  }
}
