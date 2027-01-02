use std::borrow::Borrow;
use std::time::{Duration, Instant};

use xrf_renderer_contract::{
  RenderContentKind, RenderLoadDurations, RenderLoadReport, RenderSceneId, RenderStreamingProgress,
};

use crate::scene::level::load::scene_audit::SceneAudit;
use crate::scene::level::load::scene_backlog::SceneBacklog;
use crate::scene::level::load::scene_load_blocker::SceneLoadBlocker;
use crate::scene::texture::texture_cache::TextureCache;

/// Loading progress of a scene: what the world still has to send, what the scene still has to do, whether its textures
/// are settled, and how long each kind of content took.
pub(crate) struct SceneLoad {
  /// Start of the load: when the scene was made, until the world says when it began opening the level.
  started: Instant,
  progress: RenderStreamingProgress,
  backlog: SceneBacklog,
  durations: RenderLoadDurations,
  audit: SceneAudit,
}

impl SceneLoad {
  /// Time after its scene was made in which a level that was never ready counts as opening.
  ///
  /// After it, viewports waiting for the level draw it as it is, and its sectors are added at the pace of play. An
  /// application's loading view gives way later than this.
  const OPENING_TIMEOUT: Duration = Duration::from_secs(30);

  pub(crate) fn new(started: Instant) -> Self {
    Self {
      started,
      progress: RenderStreamingProgress::default(),
      backlog: SceneBacklog::default(),
      durations: RenderLoadDurations::default(),
      audit: SceneAudit::default(),
    }
  }

  /// Records this frame's streaming progress and `backlog`, and the kinds of content that finished.
  ///
  /// Audits the blockers once the level was ready or timed out; `slots` holds every sampled texture slot.
  pub(crate) fn advance(
    &mut self,
    progress: RenderStreamingProgress,
    backlog: SceneBacklog,
    slots: &[u32],
    textures: &TextureCache,
  ) {
    self.progress = progress;
    self.backlog = backlog;

    let elapsed: Duration = self.progress.started.unwrap_or(self.started).elapsed();

    // Every kind of content has finished once the whole level has.
    if let Some(ready) = self.durations.ready {
      let since_ready: Duration = elapsed.saturating_sub(ready);
      let blockers: Vec<SceneLoadBlocker> = match self.audit.is_auditing(since_ready) {
        true => self.list_blockers(slots, textures),
        false => Vec::new(),
      };

      self.audit.audit(since_ready, blockers);

      return;
    }

    for kind in RenderContentKind::ALL {
      if !self.is_unfinished(kind)
        && let Some(duration) = Self::get_duration(&mut self.durations, kind)
      {
        duration.get_or_insert(elapsed);
      }
    }

    if self.is_ready(slots, textures) {
      self.durations.ready.get_or_insert(elapsed);
    } else if !self.is_opening() && !self.audit.has_warned_timeout() {
      let blockers: Vec<SceneLoadBlocker> = self.list_blockers(slots, textures);

      self.audit.warn_timed_out(Self::OPENING_TIMEOUT, &blockers);
    }
  }

  /// Returns whether a kind of content is still to come or still being built.
  fn is_unfinished(&self, kind: RenderContentKind) -> bool {
    self.progress.pending.contains(&kind) || self.backlog.staged.contains(&kind)
  }

  /// Returns whether an unfinished kind of content keeps the level from being ready.
  ///
  /// Helpers and the AI map that were sent again after the level was ready, and are still being built, do not: they are
  /// drawn as they were until then.
  fn is_blocking(&self, kind: RenderContentKind) -> bool {
    let is_kept_drawn: bool =
      self.has_been_ready() && matches!(kind, RenderContentKind::Helpers | RenderContentKind::AiMap);

    self.progress.pending.contains(&kind) || (self.backlog.staged.contains(&kind) && !is_kept_drawn)
  }

  /// Returns the report's duration field of a kind of content, or `None` for one that is not reported.
  fn get_duration(durations: &mut RenderLoadDurations, kind: RenderContentKind) -> Option<&mut Option<Duration>> {
    match kind {
      RenderContentKind::Sectors => Some(&mut durations.sectors),
      RenderContentKind::Objects => Some(&mut durations.spawn),
      RenderContentKind::Lights => Some(&mut durations.lights),
      RenderContentKind::Grass => Some(&mut durations.grass),
      RenderContentKind::Particles => Some(&mut durations.particles),
      RenderContentKind::Helpers | RenderContentKind::AiMap => None,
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

  /// Returns whether the level has sectors, streamed or still to come.
  pub(crate) fn has_sectors(&self) -> bool {
    self.progress.sectors_total > 0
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
      .map(SceneLoadBlocker::to_string)
      .collect();

    blockers.join(", ")
  }

  /// Returns everything that keeps the level from being ready, unsettled textures of `slots` included.
  fn list_blockers(&self, slots: &[u32], textures: &TextureCache) -> Vec<SceneLoadBlocker> {
    let unsettled: u32 = slots.len() as u32 - textures.count_settled(slots.iter().copied());

    self
      .list_blockers_besides_textures()
      .chain((unsettled > 0).then_some(SceneLoadBlocker::Textures(unsettled)))
      .collect()
  }

  /// Returns the blockers other than textures: unfinished content, updates and sectors not taken in, skeletons being
  /// read and acceleration structures not built.
  fn list_blockers_besides_textures(&self) -> impl Iterator<Item = SceneLoadBlocker> + '_ {
    let counted: [SceneLoadBlocker; 4] = [
      SceneLoadBlocker::Updates(self.backlog.updates),
      SceneLoadBlocker::Sectors(self.backlog.sectors),
      SceneLoadBlocker::Skeletons(self.progress.skeletons),
      SceneLoadBlocker::Structures(self.backlog.structures),
    ];

    RenderContentKind::ALL
      .into_iter()
      .filter(|kind| self.is_blocking(*kind))
      .map(SceneLoadBlocker::Content)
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

  use crate::scene::level::load::scene_backlog::SceneBacklog;
  use crate::scene::level::load::scene_load::SceneLoad;

  #[test]
  fn counts_resident_only_the_posted_sectors_the_scene_has_taken_in() {
    let load: SceneLoad = SceneLoad {
      progress: RenderStreamingProgress {
        sectors: 5,
        sectors_total: 8,
        bytes: 5_000,
        ..RenderStreamingProgress::default()
      },
      backlog: SceneBacklog {
        sectors: 2,
        bytes: 1_500,
        ..SceneBacklog::default()
      },
      ..SceneLoad::new(Instant::now())
    };

    assert_eq!((load.get_resident_sectors(), load.get_resident_bytes()), (3, 3_500));

    let idle: SceneLoad = SceneLoad {
      backlog: SceneBacklog::default(),
      ..load
    };

    assert_eq!(
      (idle.get_resident_sectors(), idle.get_resident_bytes()),
      (5, 5_000),
      "nothing waiting: every posted sector is resident"
    );
  }
}
