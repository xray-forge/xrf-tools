use serde::Serialize;
use xrf_game_definition::Definition;
use xrf_game_objects::{ObjectId, ObjectRegistry, ObjectSchedule, ObjectSwitching};

use crate::entity::alife_schedule_rule::AlifeScheduleRule;
use crate::entity::alife_switching::AlifeSwitching;

/// Treatment of an entity by A-Life: when it is online, and what updates it while it is not.
#[derive(Clone, Debug, Default, Definition, Eq, PartialEq, Serialize)]
pub struct AlifePart {
  /// When the entity is online. A placement may choose otherwise.
  #[field(default = "by_distance")]
  pub switching: AlifeSwitching,
  /// Rule that updates the entity offline. Without it, nothing does.
  pub schedule: Option<AlifeScheduleRule>,
}

impl AlifePart {
  /// Gives object `id` its schedule and its switching: `switching` when chosen for it, else the entity's.
  pub fn fill(&self, objects: &mut ObjectRegistry, id: ObjectId, switching: Option<ObjectSwitching>) {
    objects.set_switching(id, switching.unwrap_or_else(|| self.switching.into()));

    if let Some(rule) = self.schedule {
      objects.set_schedule(
        id,
        ObjectSchedule {
          kind: rule.into(),
          direct_control: true,
          updated: None,
        },
      );
    }
  }
}
