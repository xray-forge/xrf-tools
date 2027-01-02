use std::borrow::Borrow;
use std::time::{Duration, Instant};

use xrf_renderer_contract::{LevelPart, RenderLoadDurations, RenderLoadReport, RenderSceneId, RenderStreamingProgress};

use crate::scene::level::load::level_audit::LevelAudit;
use crate::scene::level::load::level_backlog::LevelBacklog;
use crate::scene::level::load::level_load_blocker::LevelLoadBlocker;
use crate::scene::texture::texture_cache::TextureCache;

/// Loading progress of a level: how far the world streamed it, what its scene still has to do, whether its textures are
/// settled, and how long each part took.
pub(crate) struct LevelLoad {
  /// Start of the load: when the scene was made, until the world says when it began opening the level.
  started: Instant,
  progress: RenderStreamingProgress,
  backlog: LevelBacklog,
  durations: RenderLoadDurations,
  audit: LevelAudit,
}

impl LevelLoad {
  /// Time after its scene was made in which a level that was never ready counts as opening.
  ///
  /// After it, viewports waiting for the level draw it as it is, and its sectors are added at the pace of play. An
  /// application's loading view gives way later than this.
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

  /// Records this frame's streaming progress and `backlog`, and the parts that finished. Audits the blockers once the
  /// level was ready or timed out; `slots` holds every sampled texture slot.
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

    // Every part has finished once the whole level has.
    if let Some(ready) = self.durations.ready {
      let since_ready: Duration = elapsed.saturating_sub(ready);
      let blockers: Vec<LevelLoadBlocker> = match self.audit.is_auditing(since_ready) {
        true => self.list_blockers(slots, textures),
        false => Vec::new(),
      };

      self.audit.audit(since_ready, blockers);

      return;
    }

    for part in LevelPart::LOADED {
      if self.is_done(part)
        && let Some(duration) = Self::get_duration(&mut self.durations, part)
      {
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

  /// Returns whether a part is read and built.
  fn is_done(&self, part: LevelPart) -> bool {
    self.progress.done.contains(part) && !self.backlog.staged.contains(part)
  }

  /// Returns the report's duration field of a part, or `None` for a part the load does not wait for.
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

  /// Reports the load: sectors added or failed, models, grass, lights and particles read, textures in `slots` settled,
  /// and how long each took.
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

  /// Returns the resident sector count: posted minus those still to add.
  fn get_resident_sectors(&self) -> u32 {
    self.progress.sectors.saturating_sub(self.backlog.sectors)
  }

  /// Returns the pack bytes of the resident sectors.
  pub(crate) fn get_resident_bytes(&self) -> u64 {
    self.progress.bytes.saturating_sub(self.backlog.bytes)
  }

  /// Returns whether the opening timeout was already reported.
  #[cfg(test)]
  pub(crate) fn has_warned_timeout(&self) -> bool {
    self.audit.has_warned_timeout()
  }

  /// Returns whether the level has been ready at least once since its scene was made.
  pub(crate) fn has_been_ready(&self) -> bool {
    self.durations.ready.is_some()
  }

  /// Describes for the log how long the level took to become ready, its sectors and its textures (`slots`); `None`
  /// before it was ready.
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

  /// Returns whether the level is still opening: never ready yet, and within `OPENING_TIMEOUT` of its scene being made.
  pub(crate) fn is_opening(&self) -> bool {
    !self.has_been_ready() && self.started.elapsed() < Self::OPENING_TIMEOUT
  }

  /// Returns whether everything the level opens with is resident.
  pub(crate) fn is_ready(&self, slots: impl IntoIterator<Item = impl Borrow<u32>>, textures: &TextureCache) -> bool {
    textures.is_settled(slots) && self.is_unblocked()
  }

  /// Describes what the level still waits for, for the log.
  pub(crate) fn describe_pending(&self, slots: &[u32], textures: &TextureCache) -> String {
    let blockers: Vec<String> = self
      .list_blockers(slots, textures)
      .iter()
      .map(LevelLoadBlocker::to_string)
      .collect();

    blockers.join(", ")
  }

  /// Returns everything that keeps the level from being ready, unsettled textures of `slots` included.
  fn list_blockers(&self, slots: &[u32], textures: &TextureCache) -> Vec<LevelLoadBlocker> {
    let unsettled: u32 = slots.len() as u32 - textures.count_settled(slots.iter().copied());

    self
      .list_blockers_besides_textures()
      .chain((unsettled > 0).then_some(LevelLoadBlocker::Textures(unsettled)))
      .collect()
  }

  /// Returns the blockers other than textures: unfinished parts (`LevelPart::LOADED`), updates and sectors not
  /// taken in, skeletons being read and acceleration structures not built.
  ///
  /// Before the level was ever ready, any other posted part still being built blocks it too, so its first frames lack
  /// nothing posted by then.
  fn list_blockers_besides_textures(&self) -> impl Iterator<Item = LevelLoadBlocker> + '_ {
    let counted: [LevelLoadBlocker; 4] = [
      LevelLoadBlocker::Updates(self.backlog.updates),
      LevelLoadBlocker::Sectors(self.backlog.sectors),
      LevelLoadBlocker::Skeletons(self.progress.skeletons),
      LevelLoadBlocker::Structures(self.backlog.structures),
    ];

    let staged = self
      .backlog
      .staged
      .iter()
      .filter(|part| !self.has_been_ready() && !LevelPart::LOADED.contains(part));

    LevelPart::LOADED
      .into_iter()
      .filter(|part| !self.is_done(*part))
      .chain(staged)
      .map(LevelLoadBlocker::Part)
      .chain(counted.into_iter().filter(|blocker| blocker.count() > 0))
  }

  /// Returns whether nothing but textures blocks the level.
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
        ..LevelBacklog::default()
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
