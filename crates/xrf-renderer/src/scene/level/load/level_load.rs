use std::borrow::Borrow;
use std::time::{Duration, Instant};

use xrf_renderer_contract::{LevelPart, RenderLoadDurations, RenderLoadReport, RenderSceneId, RenderStreamingProgress};

use crate::scene::texture::texture_cache::TextureCache;

/// What a level's load reports: how far its world streamed it, and whether every texture the renderer samples of it is
/// settled; and how long each part took.
pub(crate) struct LevelLoad {
  /// When its scene was made, which its load is timed from until the world says when it began opening the level.
  started: Instant,
  progress: RenderStreamingProgress,
  /// Sectors and pack bytes posted by the world but not yet taken in by the scene.
  waiting: (u32, u64),
  durations: RenderLoadDurations,
}

impl LevelLoad {
  /// How long after its scene was made a level that has not stood ready still counts as opening. After it, viewports
  /// that wait for the level draw it as it is, and its sectors go in at the standing pace. The game's loading view
  /// gives way later, so a load that never settles still leaves a level to play.
  const OPENING_MOST: Duration = Duration::from_secs(30);

  pub(crate) fn new(started: Instant) -> Self {
    Self {
      started,
      progress: RenderStreamingProgress::default(),
      waiting: (0, 0),
      durations: RenderLoadDurations::default(),
    }
  }

  /// Records this frame's streaming progress and the `waiting` sectors and bytes, and notes newly finished parts;
  /// `slots` are every sampled texture slot.
  pub(crate) fn advance(
    &mut self,
    progress: RenderStreamingProgress,
    waiting: (u32, u64),
    slots: &[u32],
    textures: &TextureCache,
  ) {
    self.progress = progress;
    self.waiting = waiting;

    // Every part has finished by the time the whole has.
    if self.durations.ready.is_some() {
      return;
    }

    let elapsed: Duration = progress.started.unwrap_or(self.started).elapsed();

    for part in LevelPart::LOADED
      .into_iter()
      .filter(|part| progress.done.contains(*part))
    {
      if let Some(duration) = Self::get_duration(&mut self.durations, part) {
        duration.get_or_insert(elapsed);
      }
    }

    if self.is_ready(slots, textures) {
      self.durations.ready.get_or_insert(elapsed);
    }
  }

  /// Where the report times a part the load waits for; none for one it does not.
  fn get_duration(durations: &mut RenderLoadDurations, part: LevelPart) -> Option<&mut Option<Duration>> {
    match part {
      LevelPart::Sectors => Some(&mut durations.sectors),
      LevelPart::Spawn => Some(&mut durations.spawn),
      LevelPart::Lights => Some(&mut durations.lights),
      LevelPart::Grass => Some(&mut durations.grass),
      LevelPart::Particles => Some(&mut durations.particles),
      LevelPart::Helpers | LevelPart::Weather | LevelPart::Motions | LevelPart::AiMap => None,
    }
  }

  /// How far the level has loaded: its sectors taken in or failed, its objects' models read, its grass, lights and
  /// particles read, and every texture it samples (`slots`) settled; and how long each took.
  pub(crate) fn describe(&self, scene: RenderSceneId, slots: &[u32], textures: &TextureCache) -> RenderLoadReport {
    let settled: u32 = textures.count_settled(slots.iter().copied());
    let total: u32 = slots.len() as u32;
    let (sectors, bytes) = self.get_resident();

    RenderLoadReport {
      scene: scene.0,
      sectors,
      sectors_total: self.progress.sectors_total,
      bytes,
      models: self.progress.models,
      models_total: self.progress.models_total,
      textures: settled,
      textures_total: total,
      is_ready: settled == total && self.are_parts_done(),
      durations: self.durations,
    }
  }

  /// Returns sectors resident in the scene and their pack bytes: posted minus waiting.
  fn get_resident(&self) -> (u32, u64) {
    let (sectors, bytes) = self.waiting;

    (
      self.progress.sectors.saturating_sub(sectors),
      self.progress.bytes.saturating_sub(bytes),
    )
  }

  /// Whether the level has been ready at least once since its scene was made.
  pub(crate) fn has_stood_ready(&self) -> bool {
    self.durations.ready.is_some()
  }

  /// Whether the level is still opening: not yet ready once, within `OPENING_MOST` of its scene being made.
  pub(crate) fn is_opening(&self) -> bool {
    !self.has_stood_ready() && self.started.elapsed() < Self::OPENING_MOST
  }

  /// Whether everything the level opens with is resident, so it draws as it will.
  pub(crate) fn is_ready(&self, slots: impl IntoIterator<Item = impl Borrow<u32>>, textures: &TextureCache) -> bool {
    textures.is_settled(slots) && self.are_parts_done()
  }

  /// What the level still waits for, said for a log: the parts not finished and the textures not settled.
  pub(crate) fn describe_pending(&self, slots: &[u32], textures: &TextureCache) -> String {
    let settled: u32 = textures.count_settled(slots.iter().copied());
    let mut pending: Vec<String> = LevelPart::LOADED
      .into_iter()
      .filter(|part| !self.progress.done.contains(*part))
      .map(|part| part.get_name().to_string())
      .collect();

    if settled < slots.len() as u32 {
      pending.push(format!("textures {settled} of {} settled", slots.len()));
    }

    pending.join(", ")
  }

  /// Whether every part the load waits for has finished (`LevelPart::LOADED`) and no posted sector still waits to be
  /// taken in. The load is done once every texture settles too.
  fn are_parts_done(&self) -> bool {
    self.progress.done.contains_all(&LevelPart::LOADED) && self.waiting.0 == 0
  }
}

#[cfg(test)]
mod tests {
  use std::time::Instant;

  use xrf_renderer_contract::RenderStreamingProgress;

  use crate::scene::level::load::level_load::LevelLoad;

  #[test]
  fn counts_resident_only_the_posted_sectors_the_scene_has_taken_in() {
    let load: LevelLoad = LevelLoad {
      progress: RenderStreamingProgress {
        sectors: 5,
        sectors_total: 8,
        bytes: 5_000,
        ..RenderStreamingProgress::default()
      },
      waiting: (2, 1_500),
      ..LevelLoad::new(Instant::now())
    };

    assert_eq!(load.get_resident(), (3, 3_500));
    assert_eq!(
      LevelLoad {
        waiting: (0, 0),
        ..load
      }
      .get_resident(),
      (5, 5_000),
      "nothing waiting: every posted sector is resident"
    );
  }
}
