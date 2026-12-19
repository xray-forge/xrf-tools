use std::borrow::Borrow;
use std::time::{Duration, Instant};

use xrf_renderer_contract::{LevelPart, RenderLoadDurations, RenderLoadReport, RenderSceneId, RenderStreamingProgress};

use crate::scene::level::load::level_audit::LevelAudit;
use crate::scene::level::load::level_backlog::LevelBacklog;
use crate::scene::level::load::level_hold::LevelHold;

use crate::scene::texture::texture_cache::TextureCache;

/// What a level's load reports: how far its world streamed it, what its scene still has to take in or make, and
/// whether every texture the renderer samples of it is settled; how long each part took; and what held it again
/// soon after it stood ready.
pub(crate) struct LevelLoad {
  /// When its scene was made, which its load is timed from until the world says when it began opening the level.
  started: Instant,
  progress: RenderStreamingProgress,
  backlog: LevelBacklog,
  durations: RenderLoadDurations,
  audit: LevelAudit,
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
      backlog: LevelBacklog::default(),
      durations: RenderLoadDurations::default(),
      audit: LevelAudit::default(),
    }
  }

  /// Records this frame's streaming progress and its scene's `backlog`, and notes newly finished parts; has what holds
  /// the level audited once it stopped opening unready, or once it stood ready; `slots` are every sampled texture slot.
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
      let holds: Vec<LevelHold> = match self.audit.is_auditing(since_ready) {
        true => self.list_holds(slots, textures),
        false => Vec::new(),
      };

      self.audit.audit(since_ready, holds);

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
    } else if !self.is_opening() && self.audit.is_overdue_unnoted() {
      let holds: Vec<LevelHold> = self.list_holds(slots, textures);

      self.audit.note_overdue(Self::OPENING_MOST, &holds);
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
      is_ready: settled == total && self.is_unheld(),
      durations: self.durations,
    }
  }

  /// Returns sectors resident in the scene and their pack bytes: posted minus those still to take in.
  fn get_resident(&self) -> (u32, u64) {
    (
      self.progress.sectors.saturating_sub(self.backlog.sectors),
      self.progress.bytes.saturating_sub(self.backlog.bytes),
    )
  }

  /// Whether the level stopped opening unready and what held it then is not logged yet.
  #[cfg(test)]
  pub(crate) fn is_overdue_unnoted(&self) -> bool {
    self.audit.is_overdue_unnoted()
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
    textures.is_settled(slots) && self.is_unheld()
  }

  /// What the level still waits for, said for a log.
  pub(crate) fn describe_pending(&self, slots: &[u32], textures: &TextureCache) -> String {
    let holds: Vec<String> = self
      .list_holds(slots, textures)
      .iter()
      .map(LevelHold::to_string)
      .collect();

    holds.join(", ")
  }

  /// Everything that holds the level from standing ready: the textures of `slots` not settled, and each of the rest
  /// (`list_holds_besides_textures`).
  fn list_holds(&self, slots: &[u32], textures: &TextureCache) -> Vec<LevelHold> {
    let unsettled: u32 = slots.len() as u32 - textures.count_settled(slots.iter().copied());

    self
      .list_holds_besides_textures()
      .chain((unsettled > 0).then_some(LevelHold::Textures(unsettled)))
      .collect()
  }

  /// What holds the level besides its textures: each part the load waits for not finished (`LevelPart::LOADED`), the
  /// sectors posted and not taken in, the skeletons being read, and the acceleration structures not built.
  fn list_holds_besides_textures(&self) -> impl Iterator<Item = LevelHold> + '_ {
    let counted: [LevelHold; 3] = [
      LevelHold::Sectors(self.backlog.sectors),
      LevelHold::Skeletons(self.progress.skeletons),
      LevelHold::Structures(self.backlog.structures),
    ];

    LevelPart::LOADED
      .into_iter()
      .filter(|part| !self.progress.done.contains(*part))
      .map(LevelHold::Part)
      .chain(counted.into_iter().filter(|hold| hold.count() > 0))
  }

  /// Whether nothing but its textures holds the level. The load is done once every texture settles too.
  fn is_unheld(&self) -> bool {
    self.list_holds_besides_textures().next().is_none()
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

    assert_eq!(load.get_resident(), (3, 3_500));
    assert_eq!(
      LevelLoad {
        backlog: LevelBacklog::default(),
        ..load
      }
      .get_resident(),
      (5, 5_000),
      "nothing waiting: every posted sector is resident"
    );
  }
}
