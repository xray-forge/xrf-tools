use xrf_game_collision::Obstacles;
use xrf_game_objects::{ObjectRecord, ObjectRegistry};
use xrf_math::glam::Vec3;

use crate::state::game_state::GameState;

impl GameState {
  /// Ticks between scans for visuals to read ahead: half a second at 10 ms a tick.
  const READ_AHEAD_TICKS: u64 = 50;

  /// Distance in metres beyond A-Life's online distance at which visuals are read ahead: a few seconds' run before an
  /// object comes online.
  const READ_AHEAD_MARGIN: f32 = 60.0;

  /// Starts reading the visuals of objects soon to come online, on the game's pool and once every
  /// [`Self::READ_AHEAD_TICKS`], so their first steps wait for no file.
  ///
  /// It covers objects on the played level within A-Life's online distance plus [`Self::READ_AHEAD_MARGIN`] of the
  /// player: creatures' body models and props' shells. It changes no result of a step, even if a read ends late or
  /// never runs.
  pub(crate) fn read_ahead(&mut self, tick: u64) {
    if !tick.is_multiple_of(Self::READ_AHEAD_TICKS) {
      return;
    }

    let Self {
      world,
      static_data,
      caches,
      level,
      ..
    } = self;
    let objects: &ObjectRegistry = &world.objects;
    let (Some(graph_level), Some(player)) = (level.graph_level, objects.get_records().get(world.player)) else {
      return;
    };
    let center: Vec3 = player.position;
    let reach: f32 = static_data.alife.get_online_distance() + Self::READ_AHEAD_MARGIN;
    let mut creatures: Vec<&str> = Vec::new();
    let mut props: Vec<&str> = Vec::new();

    for id in objects.get_level_objects(graph_level) {
      let is_near: bool = objects
        .get_records()
        .get(id)
        .is_some_and(|record: &ObjectRecord| record.position.distance_squared(center) <= reach * reach);

      if !is_near {
        continue;
      }

      if objects.get_creatures().get(id).is_some() {
        creatures.extend(objects.get_visuals().get(id).map(|visual| &*visual.name));
      } else {
        props
          .extend(Obstacles::find_prop_visual(id, objects, static_data.entities.get_solids()).map(|visual| &**visual));
      }
    }

    caches.read_ahead(creatures, props);
  }
}
