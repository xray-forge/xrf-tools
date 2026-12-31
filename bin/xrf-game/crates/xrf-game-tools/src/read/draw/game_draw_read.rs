use std::sync::Arc;

use xrf_collections::{BTreeSet, HashSet};
use xrf_game_alife::AlifeStatus;
use xrf_game_console::ConsoleAnswer;
use xrf_game_graph::LevelId;
use xrf_game_loop::LoopStepper;
use xrf_game_objects::{EntityName, IdMap, ObjectId, ObjectRecord, ObjectRegistry, ObjectSwitching};
use xrf_game_server::{GameCreatureFallsRead, GameCreaturePathsRead, GameRead};
use xrf_game_state::GameState;
use xrf_math::glam::Vec3;

use crate::draw::game_draw_kind::GameDrawKind;
use crate::read::draw::game_draw_body::GameDrawBody;
use crate::read::draw::game_draw_report::GameDrawReport;
use crate::read::draw::game_draw_squad::GameDrawSquad;
use crate::read::draw::game_draw_switch::GameDrawSwitch;

/// Read of the drawn kinds' state on the shown level.
///
/// It copies between ticks through a snapshot, so it advances no tick and is never recorded. Each kind walks one
/// registry table or the level's objects; the graph, the volumes and the navigation mesh are shared, not copied.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct GameDrawRead {
  pub(crate) kinds: BTreeSet<GameDrawKind>,
}

impl GameDrawRead {
  /// Reads the squads on `level`, each with the position of its assigned smart terrain when that is on `level` too.
  fn read_squads(objects: &ObjectRegistry, level: LevelId) -> Vec<GameDrawSquad> {
    let records: &IdMap<ObjectRecord> = objects.get_records();

    objects
      .get_groups()
      .iter()
      .filter(|(id, _)| objects.get_level(*id) == Some(level))
      .filter_map(|(id, group)| {
        Some(GameDrawSquad {
          position: records.get(id)?.position,
          is_online: group.members.iter().any(|member| objects.is_online(*member)),
          smart: group
            .smart
            .filter(|smart| objects.get_level(*smart) == Some(level))
            .and_then(|smart| records.get(smart))
            .map(|smart| smart.position),
        })
      })
      .collect()
  }

  /// Reads the positions on `level` of the smart terrains, the objects of the entities `smart_terrains`.
  fn read_smarts(objects: &ObjectRegistry, smart_terrains: &HashSet<EntityName>, level: LevelId) -> Vec<Vec3> {
    let records: &IdMap<ObjectRecord> = objects.get_records();

    objects
      .get_level_objects(level)
      .filter_map(|id| records.get(id))
      .filter(|record| smart_terrains.contains(&record.entity))
      .map(|record| record.position)
      .collect()
  }

  /// Reads the switch distances of `status` around `player`'s record, and the objects on `level` that switch by
  /// distance.
  ///
  /// Returns `None` without a player record.
  fn read_switch(
    objects: &ObjectRegistry,
    status: &AlifeStatus,
    player: ObjectId,
    level: Option<LevelId>,
  ) -> Option<GameDrawSwitch> {
    let records: &IdMap<ObjectRecord> = objects.get_records();
    let mut switch: GameDrawSwitch = GameDrawSwitch {
      actor: records.get(player)?.position,
      online_distance: status.online_distance,
      offline_distance: status.offline_distance,
      online: Vec::new(),
      offline: Vec::new(),
    };

    for id in level.into_iter().flat_map(|level| objects.get_level_objects(level)) {
      let Some(record) = records
        .get(id)
        .filter(|record| record.switching == ObjectSwitching::ByDistance)
      else {
        continue;
      };

      if objects.is_online(id) {
        switch.online.push(record.position);
      } else {
        switch.offline.push(record.position);
      }
    }

    Some(switch)
  }
}

impl GameRead for GameDrawRead {
  type Report = GameDrawReport;

  fn read(self, stepper: &LoopStepper<GameState>) -> GameDrawReport {
    let state: &GameState = stepper.get_state();
    let objects: &ObjectRegistry = &state.world.objects;
    let level: Option<LevelId> = state.level.graph_level;
    let is_drawn = |kind: GameDrawKind| self.kinds.contains(&kind);
    let on_level = |is_asked: bool| level.filter(|_| is_asked);

    GameDrawReport {
      level,
      squads: on_level(is_drawn(GameDrawKind::Squads))
        .map(|level| Self::read_squads(objects, level))
        .unwrap_or_default(),
      smarts: on_level(is_drawn(GameDrawKind::Smarts))
        .map(|level| Self::read_smarts(objects, state.static_data.entities.get_smart_terrains(), level))
        .unwrap_or_default(),
      switch: is_drawn(GameDrawKind::Switch)
        .then(|| {
          Self::read_switch(
            objects,
            &state.world.stores.alife.get_status(&state.static_data.alife, objects),
            state.world.player,
            level,
          )
        })
        .flatten(),
      graph: is_drawn(GameDrawKind::Graph).then(|| Arc::clone(&state.static_data.graph)),
      ladders: if is_drawn(GameDrawKind::Ladders) {
        state.level.contents.ladders.to_vec()
      } else {
        Vec::new()
      },
      volumes: is_drawn(GameDrawKind::Volumes).then(|| Arc::clone(state.level.volumes.get_volumes())),
      occupied: if is_drawn(GameDrawKind::Volumes) {
        state
          .world
          .stores
          .volumes
          .get_rows()
          .iter()
          .map(|row| row.placement.clone())
          .collect()
      } else {
        BTreeSet::new()
      },
      paths: if is_drawn(GameDrawKind::Paths) {
        GameCreaturePathsRead::DRAWN.read(stepper).nearest
      } else {
        Vec::new()
      },
      falls: if is_drawn(GameDrawKind::Falls) {
        GameCreatureFallsRead::DRAWN.read(stepper).nearest
      } else {
        Vec::new()
      },
      bodies: if is_drawn(GameDrawKind::Falls) {
        state
          .world
          .stores
          .rigid_bodies
          .iter()
          .filter(|(id, _)| objects.is_online(*id))
          .filter_map(|(id, body)| {
            objects.get_place(id).map(|place| GameDrawBody {
              position: place.position,
              velocity: body.velocity,
            })
          })
          .collect()
      } else {
        Vec::new()
      },
      projectiles: if is_drawn(GameDrawKind::Projectiles) {
        state
          .world
          .stores
          .projectiles
          .iter()
          .filter_map(|(id, _)| state.find_projectile(id, stepper.get_time()))
          .collect()
      } else {
        Vec::new()
      },
      navigation: state
        .level
        .navigation_mesh
        .as_ref()
        .filter(|_| is_drawn(GameDrawKind::Navigation))
        .map(Arc::clone),
    }
  }

  /// Describes how many items were read per kind.
  fn describe(report: GameDrawReport) -> ConsoleAnswer {
    ConsoleAnswer::succeed(vec![format!(
      "{} squads, {} smart terrains, {} objects switching by distance, {} ladders, {} volumes, {} paths, {} falls, \
       {} loose items, {} projectiles",
      report.squads.len(),
      report.smarts.len(),
      report
        .switch
        .map_or(0, |switch| switch.online.len() + switch.offline.len()),
      report.ladders.len(),
      report.volumes.map_or(0, |volumes| volumes.len()),
      report.paths.len(),
      report.falls.len(),
      report.bodies.len(),
      report.projectiles.len()
    )])
  }
}
