use xrf_game_console::ConsoleAnswer;
use xrf_game_loop::LoopStepper;
use xrf_game_objects::{ObjectGroup, ObjectId, ObjectRecord, ObjectRegistry};

use crate::read::game_read::GameRead;
use crate::read::inspect::game_inspect_object::GameInspectObject;
use crate::read::inspect::game_inspect_relative::GameInspectRelative;
use crate::read::inspect::game_inspect_relatives::GameInspectRelatives;
use crate::read::inspect::game_inspect_report::GameInspectReport;
use crate::read::inspect::game_inspect_target::GameInspectTarget;
use crate::state::game_state::GameState;

/// The inspect read: one object of the registry, by its id or by the slot it stands in, copied with its relations and
/// its rows of the schedule and concern tables, what it holds and a squad's members bounded. The inspector asks it, and
/// the console's `inspect`, which answers who the object is.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct GameInspectRead {
  pub target: GameInspectTarget,
}

impl GameInspectRead {
  /// How many of what an object holds, or of a squad's members, a read lists.
  const LISTED: usize = 50;

  /// The id of the object standing in `slot` now, whatever its generation; none for a slot holding none.
  fn find_in_slot(objects: &ObjectRegistry, slot: u32) -> Option<ObjectId> {
    objects
      .get_records()
      .iter_from(ObjectId::of_index(slot))
      .next()
      .map(|(id, _)| id)
      .filter(|id| id.get_index() == slot)
  }

  /// Object `id` as `objects` holds it, none where it holds no such object.
  fn copy(objects: &ObjectRegistry, id: ObjectId) -> Option<GameInspectObject> {
    let record: &ObjectRecord = objects.get_records().get(id)?;
    let squad: Option<ObjectId> = objects.get_members().get(id).map(|member| member.group);
    let group: Option<&ObjectGroup> = objects.get_groups().get(id);
    let smart: Option<ObjectId> = group
      .or_else(|| squad.and_then(|squad| objects.get_groups().get(squad)))
      .and_then(|group| group.smart);

    Some(GameInspectObject {
      id,
      record: record.clone(),
      level: objects.get_level(id),
      online_since: objects.get_online().get(id).map(|online| online.since),
      parent: objects
        .get_parent(id)
        .and_then(|parent| GameInspectRelative::find(objects, parent)),
      children: GameInspectRelatives::find(objects, objects.get_children(id), Self::LISTED),
      squad: squad.and_then(|squad| GameInspectRelative::find(objects, squad)),
      members: group.map(|group| GameInspectRelatives::find(objects, &group.members, Self::LISTED)),
      smart: smart.and_then(|smart| GameInspectRelative::find(objects, smart)),
      schedule: objects.get_schedules().get(id).copied(),
      creature: objects.get_creatures().get(id).copied(),
      trader: objects.get_traders().get(id).cloned(),
      ammo: objects.get_ammo().get(id).copied(),
    })
  }
}

impl GameRead for GameInspectRead {
  type Report = GameInspectReport;

  fn read(self, stepper: &LoopStepper<GameState>) -> GameInspectReport {
    let objects: &ObjectRegistry = &stepper.get_state().progress.objects;
    let id: Option<ObjectId> = match self.target {
      GameInspectTarget::Id(id) => Some(id),
      GameInspectTarget::Slot(slot) => Self::find_in_slot(objects, slot),
    };

    GameInspectReport {
      target: self.target,
      object: id.and_then(|id| Self::copy(objects, id)),
    }
  }

  /// Who the object is in one line, or why there is none.
  fn describe(report: GameInspectReport) -> ConsoleAnswer {
    match &report.object {
      Some(object) => ConsoleAnswer::succeed(vec![object.describe_summary()]),
      None => ConsoleAnswer::fail(report.describe_absent()),
    }
  }
}
