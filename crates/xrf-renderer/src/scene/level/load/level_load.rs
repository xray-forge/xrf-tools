use std::borrow::Borrow;
use std::time::{Duration, Instant};

use xrf_renderer_contract::{LevelPart, RenderLoadDurations, RenderLoadReport, RenderSceneId, RenderStreamingProgress};

use crate::scene::level::load::level_audit::LevelAudit;
use crate::scene::level::load::level_backlog::LevelBacklog;
use crate::scene::level::load::level_load_blocker::LevelLoadBlocker;

use crate::scene::texture::texture_cache::TextureCache;

/// What a level's load reports: how far its world streamed it, what its scene still has to take in or make, and
/// whether every texture the renderer samples of it is settled; how long each part took; and what blocked it again
/// soon after it was ready.
pub(crate) struct LevelLoad {
  /// When its scene was made, which its load is timed from until the world says when it began opening the level.
  started: Instant,
  progress: RenderStreamingProgress,
  backlog: LevelBacklog,
  durations: RenderLoadDurations,
  audit: LevelAudit,
}

impl LevelLoad {
  /// How long after its scene was made a level that has not been ready still counts as opening. After it, viewports
  /// that wait for the level draw it as it is, and its sectors go in at the standing pace. The game's loading view
  /// gives way later, so a load that never settles still leaves a level to play.
  const OPENING_TIMEOUT: Duration = Duration::from_secs(30);

  pub(crate) fn new(started: Instant) -> Self {
    Self {
      started,
      progress: RenderStreamingProgress::default(),
      backlog: LevelBacklog::default(),
      durations: RenderLoadDurations::default(),
      audit: LevelAudit::default(),
    }
  }

  /// Records this frame's streaming progress and its scene's `backlog`, and notes newly finished parts; has what blocks
  /// the level audited once it timed out opening unready, or once it was ready; `slots` are every sampled texture slot.
  pub(crate) fn advance(
    &mut self,
    progress: RenderStreamingProgress,
    backlog: LevelBacklog,
    slots: &[u32],
    textures: &TextureCache,
  ) {
    self.progress = progress;
    self.backlog = backlog;

    let elapsed: Duration = progress.started.unwrap_or(self.started).elapsed();

    // Every part has finished by the time the whole has.
    if let Some(ready) = self.durations.ready {
      let since_ready: Duration = elapsed.saturating_sub(ready);
      let blockers: Vec<LevelLoadBlocker> = match self.audit.is_auditing(since_ready) {
        true => self.list_blockers(slots, textures),
        false => Vec::new(),
      };

      self.audit.audit(since_ready, blockers);

      return;
    }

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
    } else if !self.is_opening() && !self.audit.has_warned_timeout() {
      let blockers: Vec<LevelLoadBlocker> = self.list_blockers(slots, textures);

      self.audit.warn_timed_out(Self::OPENING_TIMEOUT, &blockers);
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

    RenderLoadReport {
      scene: scene.0,
      sectors: self.get_resident_sectors(),
      sectors_total: self.progress.sectors_total,
      bytes: self.get_resident_bytes(),
      models: self.progress.models,
      models_total: self.progress.models_total,
      textures: settled,
      textures_total: total,
      texture_bytes: textures.count_bytes(slots.iter().copied()),
      is_ready: settled == total && self.is_unblocked(),
      durations: self.durations,
    }
  }

  /// Sectors resident in the scene: posted minus those still to take in.
  fn get_resident_sectors(&self) -> u32 {
    self.progress.sectors.saturating_sub(self.backlog.sectors)
  }

  /// Pack bytes of the sectors resident in the scene.
  pub(crate) fn get_resident_bytes(&self) -> u64 {
    self.progress.bytes.saturating_sub(self.backlog.bytes)
  }

  /// Whether it warned what blocked the level when its opening timed out unready.
  #[cfg(test)]
  pub(crate) fn has_warned_timeout(&self) -> bool {
    self.audit.has_warned_timeout()
  }

  /// Whether the level has been ready at least once since its scene was made.
  pub(crate) fn has_been_ready(&self) -> bool {
    self.durations.ready.is_some()
  }

  /// How long the level took to stand ready, the sectors it holds and the textures it samples (`slots`), said for a
  /// log; none before it was ready.
  pub(crate) fn describe_ready(&self, slots: &[u32], textures: &TextureCache) -> Option<String> {
    let ready: Duration = self.durations.ready?;
    let mebibytes = |bytes: u64| bytes as f64 / (1024.0 * 1024.0);

    Some(format!(
      "after {ready:.2?}, holding {} sectors of {:.1} MiB and {} textures of {:.1} MiB",
      self.get_resident_sectors(),
      mebibytes(self.get_resident_bytes()),
      slots.len(),
      mebibytes(textures.count_bytes(slots.iter().copied()))
    ))
  }

  /// Whether the level is still opening: not yet ready once, within `OPENING_TIMEOUT` of its scene being made.
  pub(crate) fn is_opening(&self) -> bool {
    !self.has_been_ready() && self.started.elapsed() < Self::OPENING_TIMEOUT
  }

  /// Whether everything the level opens with is resident, so it draws as it will.
  pub(crate) fn is_ready(&self, slots: impl IntoIterator<Item = impl Borrow<u32>>, textures: &TextureCache) -> bool {
    textures.is_settled(slots) && self.is_unblocked()
  }

  /// What the level still waits for, said for a log.
  pub(crate) fn describe_pending(&self, slots: &[u32], textures: &TextureCache) -> String {
    let blockers: Vec<String> = self
      .list_blockers(slots, textures)
      .iter()
      .map(LevelLoadBlocker::to_string)
      .collect();

    blockers.join(", ")
  }

  /// Everything that keeps the level from being ready: the textures of `slots` not settled, and each of the rest
  /// (`list_blockers_besides_textures`).
  fn list_blockers(&self, slots: &[u32], textures: &TextureCache) -> Vec<LevelLoadBlocker> {
    let unsettled: u32 = slots.len() as u32 - textures.count_settled(slots.iter().copied());

    self
      .list_blockers_besides_textures()
      .chain((unsettled > 0).then_some(LevelLoadBlocker::Textures(unsettled)))
      .collect()
  }

  /// What blocks the level besides its textures: each part the load waits for not finished (`LevelPart::LOADED`), the
  /// sectors posted and not taken in, the skeletons being read, and the acceleration structures not built.
  fn list_blockers_besides_textures(&self) -> impl Iterator<Item = LevelLoadBlocker> + '_ {
    let counted: [LevelLoadBlocker; 3] = [
      LevelLoadBlocker::Sectors(self.backlog.sectors),
      LevelLoadBlocker::Skeletons(self.progress.skeletons),
      LevelLoadBlocker::Structures(self.backlog.structures),
    ];

    LevelPart::LOADED
      .into_iter()
      .filter(|part| !self.progress.done.contains(*part))
      .map(LevelLoadBlocker::Part)
      .chain(counted.into_iter().filter(|blocker| blocker.count() > 0))
  }

  /// Whether nothing but its textures blocks the level. The load is done once every texture settles too.
  fn is_unblocked(&self) -> bool {
    self.list_blockers_besides_textures().next().is_none()
  }
}

#[cfg(test)]
mod tests {
  use std::time::Instant;

  use xrf_renderer_contract::RenderStreamingProgress;

  use crate::scene::level::load::level_backlog::LevelBacklog;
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
      backlog: LevelBacklog {
        sectors: 2,
        bytes: 1_500,
        structures: 0,
      },
      ..LevelLoad::new(Instant::now())
    };

    assert_eq!((load.get_resident_sectors(), load.get_resident_bytes()), (3, 3_500));

    let idle: LevelLoad = LevelLoad {
      backlog: LevelBacklog::default(),
      ..load
    };

    assert_eq!(
      (idle.get_resident_sectors(), idle.get_resident_bytes()),
      (5, 5_000),
      "nothing waiting: every posted sector is resident"
    );
  }
}
