use std::fmt::Display;

use xrf_game_animation::{CreatureCycle, CreatureMotion};
use xrf_game_inventory::ItemPlace;
use xrf_game_objects::{
  ObjectAmmo, ObjectCreature, ObjectId, ObjectRecord, ObjectSchedule, ObjectScheduleKind, ObjectSwitching,
  ObjectTrader, ObjectWeapon,
};
use xrf_math::glam::Vec3;

use crate::read::inspect::game_inspect_damage_model::GameInspectDamageModel;
use crate::read::inspect::game_inspect_inventory::GameInspectInventory;
use crate::read::inspect::game_inspect_relative::GameInspectRelative;
use crate::read::inspect::game_inspect_relatives::GameInspectRelatives;
use crate::read::inspect::game_inspect_stimulus::GameInspectStimulus;

/// Object copied from the registry by the inspect read between two ticks: record, level, online tick, relations, and
/// schedule and concern rows, what weighs a creature's hits and what it remembers. It formats the lines both the
/// inspector and the console show, so the two cannot drift.
#[derive(Clone, Debug, PartialEq)]
pub struct GameInspectObject {
  pub id: ObjectId,
  pub record: ObjectRecord,
  pub(crate) level: Option<u8>,
  /// Tick the object came online at; `None` while offline.
  pub(crate) online_since: Option<u64>,
  pub(crate) parent: Option<GameInspectRelative>,
  pub(crate) children: GameInspectRelatives,
  /// Squad the object belongs to; `None` when in none.
  pub(crate) squad: Option<GameInspectRelative>,
  /// Squad members; `None` when the object is no squad.
  pub(crate) members: Option<GameInspectRelatives>,
  /// Smart terrain assigned to the object as a squad or to its squad.
  pub(crate) smart: Option<GameInspectRelative>,
  pub(crate) schedule: Option<ObjectSchedule>,
  pub(crate) creature: Option<ObjectCreature>,
  /// What weighs the creature's hits; `None` for an object hits do not harm.
  pub(crate) damage_model: Option<GameInspectDamageModel>,
  /// What the creature remembers, the newest first; `None` for an object with no memory.
  pub(crate) memory: Option<Vec<GameInspectStimulus>>,
  /// The cycle the creature plays; `None` for an object that does not walk.
  pub(crate) motion: Option<CreatureMotion>,
  pub(crate) trader: Option<ObjectTrader>,
  pub(crate) ammo: Option<ObjectAmmo>,
  /// A firearm's magazine; `None` for an object that keeps none.
  pub(crate) weapon: Option<ObjectWeapon>,
  /// Where the object lies in its holder's inventory; `None` for one no owner holds.
  pub(crate) place: Option<ItemPlace>,
  /// The object's own inventory; `None` for one that keeps none.
  pub(crate) inventory: Option<GameInspectInventory>,
}

impl GameInspectObject {
  /// Returns the one-line summary: id, name, section and class.
  pub(crate) fn describe_summary(&self) -> String {
    format!(
      "{} {}: {}, class {}",
      self.id,
      self.record.name,
      self.record.section,
      self.record.class.get_class_name()
    )
  }

  /// Returns the identity lines: summary, id slot and generation, story and spawn ids, switching and online state.
  pub fn describe_object(&self) -> Vec<String> {
    let spawn: String = if self.record.spawn_id == ObjectRecord::NO_SPAWN_ID {
      String::from("none, made during play")
    } else {
      self.record.spawn_id.to_string()
    };
    let switching: &str = match self.record.switching {
      ObjectSwitching::ByDistance => "by distance from the player",
      ObjectSwitching::AlwaysOnline => "never: always online",
      ObjectSwitching::AlwaysOffline => "never: always offline",
      ObjectSwitching::Group => "with its members, as a squad",
      ObjectSwitching::Never => "never: no object that switches",
    };

    vec![
      self.describe_summary(),
      format!("slot {}, generation {}", self.id.get_index(), self.id.get_generation()),
      format!(
        "story id {}, spawn id {spawn}",
        Self::describe_option(self.record.story_id)
      ),
      format!("switches {switching}"),
      self
        .online_since
        .map_or_else(|| String::from("offline"), |tick| format!("online since tick {tick}")),
    ]
  }

  /// Returns the place lines: position and angles in engine axes, level and graph vertices.
  pub fn describe_place(&self) -> Vec<String> {
    let position: Vec3 = self.record.position;
    let angles: Vec3 = self.record.direction;

    vec![
      format!("at x {:.2} y {:.2} z {:.2}", position.x, position.y, position.z),
      format!(
        "angles x {:.1}° y {:.1}° z {:.1}°",
        angles.x.to_degrees(),
        angles.y.to_degrees(),
        angles.z.to_degrees()
      ),
      format!(
        "level {}, game vertex {}, level vertex {}",
        Self::describe_option(self.level),
        Self::describe_option(self.record.game_vertex),
        Self::describe_option(self.record.level_vertex)
      ),
    ]
  }

  /// Returns the relation lines: parent, children, squad or members, and assigned smart terrain.
  pub fn describe_relations(&self) -> Vec<String> {
    let mut lines: Vec<String> = vec![match (&self.parent, self.place) {
      (None, _) => String::from("held by nothing"),
      (Some(parent), None) => format!("held by {}", parent.describe()),
      (Some(parent), Some(place)) => format!("held by {}, in its {place}", parent.describe()),
    }];

    if self.children.count == 0 {
      lines.push(String::from("holds nothing"));
    } else {
      lines.extend(self.children.describe("holds"));
    }

    if let Some(squad) = &self.squad {
      lines.push(format!("member of squad {}", squad.describe()));
    }

    if let Some(members) = &self.members {
      lines.extend(members.describe("members"));
    }

    if self.squad.is_some() || self.members.is_some() {
      lines.push(self.smart.as_ref().map_or_else(
        || String::from("assigned to no smart terrain"),
        |smart| format!("assigned to smart terrain {}", smart.describe()),
      ));
    }

    lines
  }

  /// Returns the schedule lines: offline update kind, controller and last update tick.
  pub fn describe_schedule(&self) -> Vec<String> {
    let Some(schedule) = &self.schedule else {
      return vec![String::from("A-Life never updates it offline: it has no schedule row")];
    };
    let kind: &str = match schedule.kind {
      ObjectScheduleKind::Creature => "a creature",
      ObjectScheduleKind::SmartZone => "a smart terrain",
      ObjectScheduleKind::Group => "a squad",
    };
    let control: &str = if schedule.direct_control {
      "under A-Life's direct control"
    } else {
      "steered by a script"
    };

    vec![
      format!("{kind}, {control}"),
      schedule.updated.map_or_else(
        || String::from("not updated offline yet"),
        |tick| format!("last updated offline at tick {tick}"),
      ),
    ]
  }

  /// Returns the concern table lines: creature health, trader profile, character, rank, reputation and infinite ammo,
  /// ammo rounds, or a firearm's magazine.
  pub fn describe_concerns(&self) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();

    if let Some(creature) = &self.creature {
      lines.push(format!("health {:.2}", creature.health));
    }

    if let Some(motion) = &self.motion {
      lines.push(Self::describe_motion(motion));
    }

    if let Some(trader) = &self.trader {
      lines.push(format!(
        "profile {}, character {}",
        trader.profile,
        Self::describe_option(trader.character.as_deref())
      ));
      lines.push(format!(
        "rank {}, reputation {}",
        Self::describe_option(trader.rank),
        Self::describe_option(trader.reputation)
      ));

      if trader.is_infinite_ammo {
        lines.push(String::from("infinite ammo: reloads from nothing while alive"));
      }
    }

    if let Some(ammo) = &self.ammo {
      lines.push(format!("{} rounds left", ammo.rounds));
    }

    if let Some(weapon) = &self.weapon {
      lines.push(format!(
        "{} rounds loaded of ammo type {}",
        weapon.rounds, weapon.ammo_type
      ));
    }

    if let Some(inventory) = &self.inventory {
      lines.push(inventory.describe());
    }

    if lines.is_empty() {
      lines.push(String::from("No concern table holds it"));
    }

    lines
  }

  /// Returns the health lines of a creature: what weighs its hits, or that they are dropped; none for a non-creature.
  pub fn describe_health(&self) -> Vec<String> {
    match (&self.creature, &self.damage_model) {
      (None, _) => Vec::new(),
      (Some(_), None) => vec![String::from("no creature section: hits dropped")],
      (Some(_), Some(model)) => model.describe(),
    }
  }

  /// Returns the memory lines, two a stimulus, the newest first; none for an object with no memory.
  pub fn describe_memory(&self) -> Vec<String> {
    self
      .memory
      .iter()
      .flatten()
      .flat_map(GameInspectStimulus::describe)
      .collect()
  }

  /// Returns the motion line: the cycle and its rate, or the death motion, and the tick it began on.
  fn describe_motion(motion: &CreatureMotion) -> String {
    match &motion.cycle {
      CreatureCycle::Death(name) => format!("death {name} since tick {}", motion.started),
      cycle => format!(
        "{} ×{:.2} since tick {}",
        cycle.get_label(),
        motion.rate,
        motion.started
      ),
    }
  }

  /// Formats `value` for a line, or `none`.
  fn describe_option(value: Option<impl Display>) -> String {
    value.map_or_else(|| String::from("none"), |value| value.to_string())
  }
}
