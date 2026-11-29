use std::fmt::Display;

use xrf_game_objects::{
  ObjectAmmo, ObjectCreature, ObjectId, ObjectRecord, ObjectSchedule, ObjectScheduleKind, ObjectSwitching, ObjectTrader,
};
use xrf_math::glam::Vec3;

use crate::read::inspect::game_inspect_relative::GameInspectRelative;
use crate::read::inspect::game_inspect_relatives::GameInspectRelatives;

/// One object as the inspect read copies it from the registry between two ticks: its record, the level it stands on and
/// since when it is online, its relations (what holds it and what it holds, its squad or its members, its smart terrain),
/// and its rows of the schedule and the concern tables. It says itself as the lines the inspector and the console show,
/// so the two cannot drift.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GameInspectObject {
  pub id: ObjectId,
  pub record: ObjectRecord,
  pub level: Option<u8>,
  /// The tick it came online at, none while offline.
  pub online_since: Option<u64>,
  pub parent: Option<GameInspectRelative>,
  pub children: GameInspectRelatives,
  /// The squad it is a member of, none for an object in none.
  pub squad: Option<GameInspectRelative>,
  /// Its members where it is a squad, none for an object that is no squad.
  pub members: Option<GameInspectRelatives>,
  /// The smart terrain its squad, or it as a squad, is assigned to.
  pub smart: Option<GameInspectRelative>,
  pub schedule: Option<ObjectSchedule>,
  pub creature: Option<ObjectCreature>,
  pub trader: Option<ObjectTrader>,
  pub ammo: Option<ObjectAmmo>,
}

impl GameInspectObject {
  /// Who it is in one line: its id and name, section and class.
  pub(crate) fn describe_summary(&self) -> String {
    format!(
      "{} {}: {}, class {}",
      self.id,
      self.record.name,
      self.record.section,
      self.record.class.get_class_name()
    )
  }

  /// Who it is: the summary, its id's slot and generation, its story and spawn ids, how it switches and whether it is
  /// online.
  pub(crate) fn describe_object(&self) -> Vec<String> {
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

  /// Where it stands: its position and angles in the engine's axes, its level and its graph vertices.
  pub(crate) fn describe_place(&self) -> Vec<String> {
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

  /// What holds it and what it holds; its squad, or its members where it is one; and the smart terrain either is
  /// assigned to.
  pub(crate) fn describe_relations(&self) -> Vec<String> {
    let mut lines: Vec<String> = vec![self.parent.as_ref().map_or_else(
      || String::from("held by nothing"),
      |parent| format!("held by {}", parent.describe()),
    )];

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

  /// Whether A-Life updates it offline: its kind, who steers it and the tick it was last updated at.
  pub(crate) fn describe_schedule(&self) -> Vec<String> {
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

  /// What the concern tables hold of it: a creature's health, a trader's profile, character, rank and reputation, an
  /// ammo box's rounds; or that none holds it.
  pub(crate) fn describe_concerns(&self) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();

    if let Some(creature) = &self.creature {
      lines.push(format!("health {:.2}", creature.health));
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
    }

    if let Some(ammo) = &self.ammo {
      lines.push(format!("{} rounds left", ammo.rounds));
    }

    if lines.is_empty() {
      lines.push(String::from("No concern table holds it"));
    }

    lines
  }

  /// `value` as a line says it, `none` for none.
  fn describe_option(value: Option<impl Display>) -> String {
    value.map_or_else(|| String::from("none"), |value| value.to_string())
  }
}
