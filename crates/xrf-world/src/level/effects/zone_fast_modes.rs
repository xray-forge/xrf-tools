use std::sync::Arc;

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

/// Whether each of a level's zones runs fast or slow (`eFastMode`), switched once a frame for the whole level as the
/// engines switch it in `CCustomZone::shedule_Update`: slow while the driving camera stands farther than the engine's
/// `FASTMODE_DISTANCE` outside the zone's sphere (`o_switch_2_slow`), fast again once it comes back
/// (`o_switch_2_fast`). The camera stands for the actor, whom the extended engine measures from where the vanilla
/// engine takes the camera.
///
/// Every zone runs fast from its spawn, as `net_Spawn` switches it, and until the zones are read. Slowed, a torrid zone
/// puts its idle light out on both engines (`light_in_slow_mode`), and on the extended engine every zone stops its idle
/// particles and sound (`StopIdleParticles`).
pub(crate) struct ZoneFastModes {
  pending: LoaderOnce<WorldLevelZones>,
  zones: WorldLevelZones,
  /// The zones running slow, by their spawned objects' ids.
  slow: HashSet<u16>,
}

impl ZoneFastModes {
  /// `FASTMODE_DISTANCE` of the vanilla engine's `CustomZone.cpp`, metres outside a zone's sphere.
  const VANILLA_DISTANCE: f32 = 50.0;

  /// `FASTMODE_DISTANCE` of the extended engine's `CustomZone.cpp`, metres outside a zone's sphere.
  const EXTENDED_DISTANCE: f32 = 100.0;

  /// Starts reading the zones of `source` on the workers, every zone fast until they are read.
  pub(crate) fn start(source: &Arc<dyn WorldLevelSource>, workers: &LoadWorkers) -> Self {
    Self {
      pending: Self::read(source, workers),
      zones: WorldLevelZones::default(),
      slow: HashSet::new(),
    }
  }

  /// Reads the zones again from `source`, a next source whose spawn changed; the zones read before switch on until the
  /// new ones are read.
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

  /// Switches each zone by where `eye`, the driving camera, stands in engine space, a zone a motion carries measured
  /// as `motions` places and turns it this frame.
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

  /// Whether the zone spawned as object `id` runs slow this frame.
  pub(crate) fn is_slow(&self, id: u16) -> bool {
    self.slow.contains(&id)
  }

  /// Whether the zone spawned as object `id` has its idle particles and sound stopped this frame: slow, on the extended
  /// engine.
  pub(crate) fn is_idle_stopped(&self, id: u16) -> bool {
    self.zones.engine == XrayEngine::Extended && self.is_slow(id)
  }

  /// The zones running slow this frame, by their spawned objects' ids.
  pub(crate) fn list_slow(&self) -> &HashSet<u16> {
    &self.slow
  }

  /// `FASTMODE_DISTANCE` of the engine's zones.
  fn get_fast_distance(engine: XrayEngine) -> f32 {
    match engine {
      XrayEngine::Vanilla => Self::VANILLA_DISTANCE,
      XrayEngine::Extended => Self::EXTENDED_DISTANCE,
    }
  }

  /// How a zone stands this frame: as its motion has it, else as it spawned.
  fn place(zone: &WorldZone, motions: &mut LevelObjectMotions) -> Mat4 {
    zone
      .motion
      .as_deref()
      .and_then(|motion| motions.get_pose(motion))
      .map_or(zone.transform, |pose| pose.transform)
  }
}
