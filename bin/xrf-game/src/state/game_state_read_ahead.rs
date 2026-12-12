use xrf_game_collision::Obstacles;
use xrf_game_objects::{ObjectRecord, ObjectRegistry};
use xrf_math::glam::Vec3;

use crate::state::game_state::GameState;
use crate::state::game_static_data::GameStaticData;

impl GameState {
  /// Ticks between scans for visuals to read ahead: half a second at the loop's 10 ms step.
  const READ_AHEAD_TICKS: u64 = 50;

  /// Metres past A-Life's online distance an object's visuals are read ahead: a few seconds' run before it comes
  /// online.
  const READ_AHEAD_MARGIN: f32 = 60.0;

  /// Starts reading on the game's pool, every [`Self::READ_AHEAD_TICKS`], the visuals objects on the played level within
  /// A-Life's online distance and [`Self::READ_AHEAD_MARGIN`] of the player need once online: a creature's hitbox set
  /// and a prop's shell, so their first steps online wait on no file. A read changes nothing a step decides: what a
  /// visual reads as is the same whether its read ran ahead, ended late or never ran.
  pub(crate) fn read_ahead(&mut self, tick: u64) {
    if !tick.is_multiple_of(Self::READ_AHEAD_TICKS) {
      return;
    }

    let Self {
      world,
      static_data: GameStaticData {
        alife,
        hit_boxes,
        shells,
        ..
      },
      level,
      ..
    } = self;
    let objects: &ObjectRegistry = &world.objects;
    let (Some(graph_level), Some(player)) = (level.graph_level, objects.get_records().get(world.player)) else {
      return;
    };
    let center: Vec3 = player.position;
    let reach: f32 = alife.settings.get_online_distance() + Self::READ_AHEAD_MARGIN;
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
        props.extend(Obstacles::find_prop_visual((id, objects)).map(|visual| &**visual));
      }
    }

    hit_boxes.read_ahead(creatures);
    shells.read_ahead(props);
  }
}
