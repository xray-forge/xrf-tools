use std::sync::Arc;

use xray_spawn::SpawnId;
use xrf_collections::HashSet;
use xrf_engine_target::XrayEngine;
use xrf_math::glam::{Mat4, Vec3};
use xrf_streaming::LoadWorkers;

use crate::host::world_level_read::WorldLevelRead;
use crate::host::world_level_source::WorldLevelSource;
use crate::host::zone::world_level_zones::WorldLevelZones;
use crate::host::zone::world_zone::WorldZone;
use crate::level::effects::level_object_motions::LevelObjectMotions;
use crate::level::loading::loader_once::LoaderOnce;

/// Fast or slow mode of each zone of a level (`eFastMode`), switched once per frame as in
/// `CCustomZone::shedule_Update`.
///
/// A zone is slow while the driving camera is farther than `FASTMODE_DISTANCE` from its sphere (`o_switch_2_slow`), and
/// fast again closer (`o_switch_2_fast`). The camera stands in for the actor, from whom the extended engine measures;
/// the vanilla engine measures from the camera. Every zone is fast from its spawn (`net_Spawn`) and until the zones are
/// read.
///
/// A slow torrid zone turns its idle light off on both engines (`light_in_slow_mode`). On the extended engine every
/// slow zone also stops its idle particles and sound (`StopIdleParticles`).
pub(crate) struct ZoneFastModes {
  pending: LoaderOnce<WorldLevelZones>,
  zones: WorldLevelZones,
  /// Spawn ids of the slow zones.
  slow: HashSet<SpawnId>,
}

impl ZoneFastModes {
  /// Distance from a zone's sphere in metres, `FASTMODE_DISTANCE` of the vanilla engine's `CustomZone.cpp`.
  const VANILLA_DISTANCE: f32 = 50.0;

  /// Distance from a zone's sphere in metres, `FASTMODE_DISTANCE` of the extended engine's `CustomZone.cpp`.
  const EXTENDED_DISTANCE: f32 = 100.0;

  /// Starts reading the zones of `source` on the workers; every zone is fast until they are read.
  pub(crate) fn start(source: &Arc<dyn WorldLevelSource>, workers: &LoadWorkers) -> Self {
    Self {
      pending: Self::read(source, workers),
      zones: WorldLevelZones::default(),
      slow: HashSet::new(),
    }
  }

  /// Reads the zones again from `source`, whose spawn changed; the old zones keep switching until then.
  pub(crate) fn reload(&mut self, source: &Arc<dyn WorldLevelSource>, workers: &LoadWorkers) {
    self.pending = Self::read(source, workers);
  }

  fn read(source: &Arc<dyn WorldLevelSource>, workers: &LoadWorkers) -> LoaderOnce<WorldLevelZones> {
    let reader: Arc<dyn WorldLevelSource> = Arc::clone(source);

    LoaderOnce::spawn(
      workers,
      "zones",
      &source.launch_inputs(workers, WorldLevelRead::Zones),
      move || {
        reader
          .read_zones()
          .inspect_err(|error| log::error!("The level's zones cannot be switched: {error}"))
          .ok()
      },
    )
  }

  /// Switches each zone by its distance from `eye`, the driving camera in engine space; `motions` place the moving
  /// zones.
  pub(crate) fn advance(&mut self, eye: Vec3, motions: &mut LevelObjectMotions) {
    if let Some(zones) = self.pending.take() {
      self.zones = zones;
    }

    let distance: f32 = Self::get_fast_distance(self.zones.engine);

    self.slow.clear();

    for zone in &self.zones.zones {
      let transform: Mat4 = Self::place(zone, motions);

      if zone.get_distance(&transform, eye) > distance {
        self.slow.insert(zone.id);
      }
    }
  }

  /// Returns whether the zone of spawn id `id` is slow this frame.
  pub(crate) fn is_slow(&self, id: SpawnId) -> bool {
    self.slow.contains(&id)
  }

  /// Returns whether the zone of spawn id `id` has its idle particles and sound stopped, which only the extended
  /// engine does for a slow zone.
  pub(crate) fn is_idle_stopped(&self, id: SpawnId) -> bool {
    self.zones.engine == XrayEngine::Extended && self.is_slow(id)
  }

  /// Lists the slow zones of this frame by their spawn ids.
  pub(crate) fn list_slow(&self) -> &HashSet<SpawnId> {
    &self.slow
  }

  /// Returns the `FASTMODE_DISTANCE` of `engine`.
  fn get_fast_distance(engine: XrayEngine) -> f32 {
    match engine {
      XrayEngine::Vanilla => Self::VANILLA_DISTANCE,
      XrayEngine::Extended => Self::EXTENDED_DISTANCE,
    }
  }

  /// Returns the transform of a zone this frame, from its motion if it has one, else from its spawn.
  fn place(zone: &WorldZone, motions: &mut LevelObjectMotions) -> Mat4 {
    zone
      .motion
      .as_deref()
      .and_then(|motion| motions.get_pose(motion))
      .map_or(zone.transform, |pose| pose.transform)
  }
}
