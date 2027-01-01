use std::fmt::Display;

use xrf_game_animation::{CreatureCycle, CreatureMotion};
use xrf_game_objects::{
  ObjectAmmo, ObjectCreature, ObjectId, ObjectRecord, ObjectSchedule, ObjectScheduleKind, ObjectSwitching,
  ObjectTrader, ObjectWeapon, PlacementKey,
};
use xrf_math::glam::Vec3;

use crate::read::inspect::game_inspect_attribute::GameInspectAttribute;
use crate::read::inspect::game_inspect_damage_model::GameInspectDamageModel;
use crate::read::inspect::game_inspect_effect::GameInspectEffect;
use crate::read::inspect::game_inspect_inventory::GameInspectInventory;
use crate::read::inspect::game_inspect_projectile::GameInspectProjectile;
use crate::read::inspect::game_inspect_relative::GameInspectRelative;
use crate::read::inspect::game_inspect_relatives::GameInspectRelatives;
use crate::read::inspect::game_inspect_rigid_body::GameInspectRigidBody;
use crate::read::inspect::game_inspect_stimulus::GameInspectStimulus;
use crate::read::inspect::game_inspect_worn_item::GameInspectWornItem;
use crate::read::relations::game_object_relation_report::GameObjectRelationReport;
use crate::read::relations::game_object_relation_subject::GameObjectRelationSubject;
use crate::read::relations::game_relation_reading::GameRelationReading;
use crate::read::weapon::game_attack_reading::GameAttackReading;

/// Object copied by the inspect read. The inspector and the console both show its lines.
#[derive(Clone, Debug, PartialEq)]
pub struct GameInspectObject {
  pub id: ObjectId,
  pub record: ObjectRecord,
  /// Name of its level; `None` off the graph.
  pub(crate) level: Option<String>,
  /// Tick the object came online at; `None` while offline.
  pub(crate) online_since: Option<u64>,
  pub(crate) parent: Option<GameInspectRelative>,
  pub(crate) children: GameInspectRelatives,
  /// Squad the object belongs to; `None` when in none.
  pub(crate) squad: Option<GameInspectRelative>,
  /// Members of the squad; `None` when the object is no squad.
  pub(crate) members: Option<GameInspectRelatives>,
  /// Smart terrain assigned to the object or to its squad.
  pub(crate) smart: Option<GameInspectRelative>,
  /// Volumes the creature is inside of.
  pub(crate) volumes: GameInspectRelatives,
  /// Creatures inside the object's own volume.
  pub(crate) occupants: GameInspectRelatives,
  /// Faction of a person or a squad; `None` for any other.
  pub(crate) faction: Option<String>,
  /// Species of a creature; `None` for any other.
  pub(crate) species: Option<String>,
  /// Its regard for the player; `None` for the player and where nothing tells.
  pub(crate) to_player: Option<GameRelationReading>,
  /// Regard of the player for it.
  pub(crate) from_player: Option<GameRelationReading>,
  pub(crate) schedule: Option<ObjectSchedule>,
  pub(crate) creature: Option<ObjectCreature>,
  /// Damage model of a creature; `None` for an object without one.
  pub(crate) damage_model: Option<GameInspectDamageModel>,
  /// Effects on a creature, in the order first put on; `None` for an object that is no creature online.
  pub(crate) effects: Option<Vec<GameInspectEffect>>,
  /// Attributes of a creature; `None` for an object that is no creature online.
  pub(crate) attributes: Option<Vec<GameInspectAttribute>>,
  /// Items a creature wears, with what each changes; `None` for an object that is no creature online.
  pub(crate) worn: Option<Vec<GameInspectWornItem>>,
  /// Memory of a creature, newest first; `None` for an object without one.
  pub(crate) memory: Option<Vec<GameInspectStimulus>>,
  /// Cycle the creature plays; `None` for an object that does not walk.
  pub(crate) motion: Option<CreatureMotion>,
  pub(crate) trader: Option<ObjectTrader>,
  pub(crate) ammo: Option<ObjectAmmo>,
  /// Magazine of a firearm; `None` for other objects.
  pub(crate) weapon: Option<ObjectWeapon>,
  /// Magazine of the second attack built into a firearm; `None` until it was first loaded.
  pub(crate) secondary_weapon: Option<ObjectWeapon>,
  /// Ways a weapon attacks, with every value of each; empty for other objects.
  pub(crate) attacks: Vec<GameAttackReading>,
  /// Flight of a projectile; `None` for an object that flies nowhere.
  pub(crate) projectile: Option<GameInspectProjectile>,
  /// Fall of a loose item; `None` for an object at rest or held.
  pub(crate) rigid_body: Option<GameInspectRigidBody>,
  /// Name of its slot in the holder's inventory, or of the pack; `None` when no owner holds it.
  pub(crate) place: Option<String>,
  /// Inventory of the object; `None` when it keeps none.
  pub(crate) inventory: Option<GameInspectInventory>,
}

impl GameInspectObject {
  /// Describes the object on one line: id, name and entity.
  pub(crate) fn describe_summary(&self) -> String {
    format!("{} {}: {}", self.id, self.record.name, self.record.entity)
  }

  /// Describes the identity: summary, id slot and generation, placement and story id, switching and online state.
  pub fn describe_object(&self) -> Vec<String> {
    let placement: &str = self
      .record
      .placement
      .as_ref()
      .map_or("none, made during play", PlacementKey::as_str);
    let switching: &str = match self.record.switching {
      ObjectSwitching::ByDistance => "by distance from the player",
      ObjectSwitching::AlwaysOnline => "never: always online",
      ObjectSwitching::AlwaysOffline => "never: always offline",
      ObjectSwitching::Group => "with its members, as a squad",
    };

    vec![
      self.describe_summary(),
      format!("slot {}, generation {}", self.id.get_index(), self.id.get_generation()),
      format!(
        "placement {placement}, story id {}",
        Self::describe_option(self.record.story_id.as_ref())
      ),
      format!("switches {switching}"),
      self
        .online_since
        .map_or_else(|| String::from("offline"), |tick| format!("online since tick {tick}")),
    ]
  }

  /// Describes the place: position and angles in engine axes, level and graph vertices.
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
        "level {}, game vertex {}",
        Self::describe_option(self.level.as_ref()),
        Self::describe_option(self.record.game_vertex)
      ),
    ]
  }

  /// Describes the relations: parent, children, squad or members, assigned smart terrain, who is inside what, and who
  /// it and the player are to each other.
  pub fn describe_relations(&self) -> Vec<String> {
    let mut lines: Vec<String> = vec![match (&self.parent, &self.place) {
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

    for (title, list) in [("inside volumes", &self.volumes), ("creatures inside", &self.occupants)] {
      if list.count > 0 {
        lines.extend(list.describe(title));
      }
    }

    if self.faction.is_some() || self.species.is_some() {
      lines.push(GameObjectRelationSubject::describe_kinds(
        self.faction.as_deref(),
        self.species.as_deref(),
      ));
    }

    for (title, reading) in [
      ("regards the player", &self.to_player),
      ("the player regards it", &self.from_player),
    ] {
      if reading.is_some() {
        lines.push(format!(
          "{title}: {}",
          GameObjectRelationReport::describe_regard(reading.as_ref())
        ));
      }
    }

    lines
  }

  /// Describes the schedule: the kind of offline update, the controller and the last update's tick.
  pub fn describe_schedule(&self) -> Vec<String> {
    let Some(schedule) = &self.schedule else {
      return vec![String::from("A-Life never updates it offline: it has no schedule row")];
    };
    let kind: &str = match schedule.kind {
      ObjectScheduleKind::Creature => "a creature",
      ObjectScheduleKind::SmartTerrain => "a smart terrain",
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

  /// Describes a creature's health, a trader's profile, an ammo box's rounds or a firearm's magazine.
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

    if let Some(weapon) = &self.secondary_weapon {
      lines.push(format!(
        "{} rounds loaded for its second attack, of ammo type {}",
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

  /// Describes the damage model of a creature, or that its hits are dropped; empty for other objects.
  pub fn describe_health(&self) -> Vec<String> {
    match (&self.creature, &self.damage_model) {
      (None, _) => Vec::new(),
      (Some(_), None) => vec![String::from("no creature: hits dropped")],
      (Some(_), Some(model)) => model.describe(),
    }
  }

  /// Describes the ways a weapon attacks, with every value of each and what makes it so; empty for other objects.
  pub fn describe_attacks(&self) -> Vec<String> {
    self.attacks.iter().flat_map(GameAttackReading::describe).collect()
  }

  /// Describes the flight of a projectile; empty for other objects.
  pub fn describe_projectile(&self) -> Vec<String> {
    self
      .projectile
      .as_ref()
      .map_or_else(Vec::new, GameInspectProjectile::describe)
  }

  /// Describes the fall of a loose item; empty for other objects.
  pub fn describe_rigid_body(&self) -> Vec<String> {
    self
      .rigid_body
      .as_ref()
      .map_or_else(Vec::new, GameInspectRigidBody::describe)
  }

  /// Describes the effects on a creature, in the order first put on; empty when there are none.
  pub fn describe_effects(&self) -> Vec<String> {
    self
      .effects
      .iter()
      .flatten()
      .flat_map(GameInspectEffect::describe)
      .collect()
  }

  /// Describes the items a creature wears with what each changes; empty when it wears none.
  pub fn describe_worn(&self) -> Vec<String> {
    self
      .worn
      .iter()
      .flatten()
      .flat_map(GameInspectWornItem::describe)
      .collect()
  }

  /// Describes each attribute of a creature on one line; empty for an object that is no creature online.
  pub fn describe_attributes(&self) -> Vec<String> {
    self
      .attributes
      .iter()
      .flatten()
      .map(GameInspectAttribute::describe)
      .collect()
  }

  /// Describes the memory in two lines per stimulus, newest first; empty for an object without one.
  pub fn describe_memory(&self) -> Vec<String> {
    self
      .memory
      .iter()
      .flatten()
      .flat_map(GameInspectStimulus::describe)
      .collect()
  }

  /// Describes the cycle and its rate, or the death motion, and the tick it began at.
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

  /// Formats `value`, or `none`.
  fn describe_option(value: Option<impl Display>) -> String {
    value.map_or_else(|| String::from("none"), |value| value.to_string())
  }
}
