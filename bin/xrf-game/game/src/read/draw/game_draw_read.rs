use std::collections::BTreeSet;
use std::sync::Arc;

use xrf_game_alife::AlifeStatus;
use xrf_game_console::ConsoleAnswer;
use xrf_game_loop::LoopStepper;
use xrf_game_objects::{IdMap, ObjectId, ObjectRecord, ObjectRegistry, ObjectSwitching};
use xrf_math::glam::Vec3;
use xrf_spawn::ClsId;

use crate::draw::game_draw_kind::GameDrawKind;
use crate::read::draw::game_draw_report::GameDrawReport;
use crate::read::draw::game_draw_squad::GameDrawSquad;
use crate::read::draw::game_draw_switch::GameDrawSwitch;
use crate::read::game_read::GameRead;
use crate::state::game_state::GameState;

/// The drawing's read: for each kind drawn, what of the state it draws on the shown level, copied between two ticks
/// through a snapshot, which moves no tick and is never recorded. Each walk is one of the registry's tables or the
/// level's objects; the graph is shared, not copied.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct GameDrawRead {
  pub kinds: BTreeSet<GameDrawKind>,
}

impl GameDrawRead {
  /// The squads standing on `level` with where each smart terrain they are assigned to stands, where it stands on
  /// `level` too.
  fn read_squads(objects: &ObjectRegistry, level: u8) -> Vec<GameDrawSquad> {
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

  /// Where each smart terrain standing on `level` stands.
  fn read_smarts(objects: &ObjectRegistry, level: u8) -> Vec<Vec3> {
    let records: &IdMap<ObjectRecord> = objects.get_records();

    objects
      .get_level_objects(level)
      .filter_map(|id| records.get(id))
      .filter(|record| record.class == ClsId::SmrtTrrn)
      .map(|record| record.position)
      .collect()
  }

  /// The switch round the `player`'s record at `status`'s distances, and where the objects on `level` switching by
  /// them stand; none where the registry holds no record of the player.
  fn read_switch(
    objects: &ObjectRegistry,
    status: &AlifeStatus,
    player: ObjectId,
    level: Option<u8>,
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
    let objects: &ObjectRegistry = &state.progress.objects;
    let level: Option<u8> = state.level.graph_level;
    let is_drawn = |kind: GameDrawKind| self.kinds.contains(&kind);
    let on_level = |is_asked: bool| level.filter(|_| is_asked);

    GameDrawReport {
      level,
      squads: on_level(is_drawn(GameDrawKind::Squads))
        .map(|level| Self::read_squads(objects, level))
        .unwrap_or_default(),
      smarts: on_level(is_drawn(GameDrawKind::Smarts))
        .map(|level| Self::read_smarts(objects, level))
        .unwrap_or_default(),
      switch: is_drawn(GameDrawKind::Switch)
        .then(|| {
          Self::read_switch(
            objects,
            &state.progress.alife.get_status(objects),
            state.progress.player,
            level,
          )
        })
        .flatten(),
      graph: is_drawn(GameDrawKind::Graph).then(|| Arc::clone(&state.progress.alife.get_data().graph)),
    }
  }

  /// How much was read of each kind.
  fn describe(report: GameDrawReport) -> ConsoleAnswer {
    ConsoleAnswer::succeed(vec![format!(
      "{} squads, {} smart terrains, {} objects switching by distance",
      report.squads.len(),
      report.smarts.len(),
      report
        .switch
        .map_or(0, |switch| switch.online.len() + switch.offline.len())
    )])
  }
}
